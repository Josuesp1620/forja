use std::sync::Arc;

use axum::Router;
use axum::body::Body;
use axum::http::{Request, StatusCode, header};
use crisol_core::{Domain, DomainOperator, FieldValues};
use crisol_loader::{LanguageInstaller, ModuleInstaller, TranslationCatalog, TranslationOverwrite};
use crisol_module_base::BaseModule;
use crisol_orm::{Environment, Module, RegistryBuilder, SearchOptions};
use crisol_security::{Authenticator, PermissionEngine};
use crisol_server::{CrisolServer, ServerState};
use http_body_util::BodyExt;
use serde_json::{Value, json};
use sqlx::postgres::PgPoolOptions;
use sqlx::{AssertSqlSafe, Executor};
use tower::ServiceExt;

struct TestServer {
    router: Router,
}

impl TestServer {
    async fn start(name: &str) -> Self {
        let url = std::env::var("DATABASE_URL").expect("DATABASE_URL");
        let database = format!(
            "{}_{name}",
            std::env::var("CRISOL_TEST_DATABASE_PREFIX")
                .unwrap_or_else(|_| "crisol_test".to_owned())
        );
        let admin = PgPoolOptions::new()
            .max_connections(1)
            .connect(&url)
            .await
            .unwrap();
        admin
            .execute(AssertSqlSafe(format!(
                "DROP DATABASE IF EXISTS {database} WITH (FORCE)"
            )))
            .await
            .unwrap();
        admin
            .execute(AssertSqlSafe(format!("CREATE DATABASE {database}")))
            .await
            .unwrap();
        let (server, _) = url.rsplit_once('/').unwrap();
        let pool = PgPoolOptions::new()
            .max_connections(4)
            .connect(&format!("{server}/{database}"))
            .await
            .unwrap();
        let modules: Vec<&dyn Module> = vec![&BaseModule];
        let registry = Arc::new(RegistryBuilder::build(&modules, &["base".to_owned()]).unwrap());
        let translations = Arc::new(TranslationCatalog::from_modules(&modules).unwrap());
        let mut environment = Environment::begin(registry.clone(), &pool).await.unwrap();
        ModuleInstaller::install(&mut environment, &modules)
            .await
            .unwrap();
        LanguageInstaller::install(
            &mut environment,
            &translations,
            &["es_PE".to_owned()],
            TranslationOverwrite::UpdatableRecords,
        )
        .await
        .unwrap();
        Authenticator::set_password(&mut environment, "admin", "admin-password")
            .await
            .unwrap();
        let admin_domain = Domain::condition("login", DomainOperator::Equal, json!("admin"));
        let admin = environment
            .search("res.users", &admin_domain, &SearchOptions::new())
            .await
            .unwrap();
        admin
            .write(&mut environment, FieldValues::new().with("lang", "es_PE"))
            .await
            .unwrap();
        environment.commit().await.unwrap();
        let state = ServerState {
            registry,
            pool,
            translations,
            permissions: PermissionEngine::new(),
            secure_cookie: false,
        };
        Self {
            router: CrisolServer::router(state, None),
        }
    }

    async fn call(
        &self,
        method: &str,
        path: &str,
        cookie: Option<&str>,
        body: Value,
    ) -> (StatusCode, Value, Option<String>) {
        let mut request = Request::builder()
            .method(method)
            .uri(path)
            .header(header::CONTENT_TYPE, "application/json");
        if let Some(cookie) = cookie {
            request = request.header(header::COOKIE, cookie);
        }
        let body = if method == "GET" {
            Body::empty()
        } else {
            Body::from(body.to_string())
        };
        let response = self
            .router
            .clone()
            .oneshot(request.body(body).unwrap())
            .await
            .unwrap();
        let status = response.status();
        let cookie = response
            .headers()
            .get(header::SET_COOKIE)
            .and_then(|value| value.to_str().ok())
            .and_then(|value| value.split(';').next())
            .map(str::to_owned);
        let bytes = response.into_body().collect().await.unwrap().to_bytes();
        let json = serde_json::from_slice(&bytes).unwrap_or(Value::Null);
        (status, json, cookie)
    }

    async fn country(&self, cookie: &str, code: &str) -> i64 {
        let (_, found, _) = self
            .call(
                "POST",
                "/api/v1/models/res.country/search_read",
                Some(cookie),
                json!({ "domain": [["code", "=", code]], "fields": ["name"] }),
            )
            .await;
        found["records"][0]["id"]
            .as_i64()
            .expect("country by ISO code")
    }

    async fn login(&self, login: &str, password: &str) -> String {
        let (status, _, cookie) = self
            .call(
                "POST",
                "/api/v1/session/login",
                None,
                json!({ "login": login, "password": password }),
            )
            .await;
        assert_eq!(status, StatusCode::OK);
        cookie.expect("session cookie")
    }
}

#[tokio::test]
async fn login_session_and_logout() {
    let server = TestServer::start("api_session").await;
    let (status, body, _) = server
        .call("GET", "/api/v1/session", None, json!(null))
        .await;
    assert_eq!(
        (status, body["error"]["code"].as_str()),
        (StatusCode::UNAUTHORIZED, Some("not_authenticated"))
    );
    let (status, _, _) = server
        .call(
            "POST",
            "/api/v1/session/login",
            None,
            json!({ "login": "admin", "password": "wrong-password" }),
        )
        .await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);

    let cookie = server.login("admin", "admin-password").await;
    let (status, body, _) = server
        .call("GET", "/api/v1/session", Some(&cookie), json!(null))
        .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body["user"]["login"], "admin");
    assert!(
        body["groups"]
            .as_array()
            .unwrap()
            .contains(&json!("base.group_system"))
    );

    let (status, _, _) = server
        .call("POST", "/api/v1/session/logout", Some(&cookie), json!({}))
        .await;
    assert_eq!(status, StatusCode::NO_CONTENT);
    let (status, _, _) = server
        .call("GET", "/api/v1/session", Some(&cookie), json!(null))
        .await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);
}

#[tokio::test]
async fn crud_with_audit_translations_and_hidden_secrets() {
    let server = TestServer::start("api_crud").await;
    let cookie = server.login("admin", "admin-password").await;
    let peru = server.country(&cookie, "PE").await;
    let models = "/api/v1/models";
    let (_, fields, _) = server
        .call(
            "GET",
            &format!("{models}/res.partner/fields"),
            Some(&cookie),
            json!(null),
        )
        .await;
    assert_eq!(
        fields["city"]["string"], "Ciudad",
        "labels are ir.model.fields records translated to the user's language"
    );
    let (_, user_fields, _) = server
        .call(
            "GET",
            &format!("{models}/res.users/fields"),
            Some(&cookie),
            json!(null),
        )
        .await;
    assert!(user_fields.get("password_hash").is_none());

    let (status, created, _) = server
        .call(
            "POST",
            &format!("{models}/res.partner/create"),
            Some(&cookie),
            json!({ "values": { "name": "Acme", "country_id": peru } }),
        )
        .await;
    assert_eq!(status, StatusCode::OK, "{created}");
    let id = created["id"].as_i64().unwrap();
    let (_, found, _) = server
        .call(
            "POST",
            &format!("{models}/res.partner/search_read"),
            Some(&cookie),
            json!({ "domain": [["name", "=", "Acme"]], "fields": ["name", "country_id"] }),
        )
        .await;
    assert_eq!(found["total"], 1);
    assert_eq!(
        found["records"][0]["country_id"],
        json!([peru, "Perú"]),
        "country names are translated records"
    );

    let (status, _, _) = server
        .call(
            "POST",
            &format!("{models}/res.partner/write"),
            Some(&cookie),
            json!({ "ids": [id], "values": { "city": "Lima" } }),
        )
        .await;
    assert_eq!(status, StatusCode::OK);
    let (_, audit, _) = server
        .call(
            "POST",
            &format!("{models}/audit.log/search_read"),
            Some(&cookie),
            json!({ "fields": ["operation", "model"] }),
        )
        .await;
    assert_eq!(audit["total"], 2);

    let (_, users, _) = server
        .call(
            "POST",
            &format!("{models}/res.users/read"),
            Some(&cookie),
            json!({ "ids": [1] }),
        )
        .await;
    assert!(users["records"][0].get("password_hash").is_none());
    let (status, _, _) = server
        .call(
            "POST",
            &format!("{models}/res.users/write"),
            Some(&cookie),
            json!({ "ids": [1], "values": { "password_hash": "x" } }),
        )
        .await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
}

#[tokio::test]
async fn internal_users_get_no_settings_and_no_writes_on_admin_models() {
    let server = TestServer::start("api_access").await;
    let admin = server.login("admin", "admin-password").await;
    let models = "/api/v1/models";
    let (status, created, _) = server
        .call(
            "POST",
            &format!("{models}/res.users/create"),
            Some(&admin),
            json!({ "values": { "name": "Ana", "login": "ana", "lang": "es_PE", "company_id": 1, "company_ids": [1], "group_ids": [1, 4] } }),
        )
        .await;
    assert_eq!(status, StatusCode::OK, "{created}");
    {
        let url = std::env::var("DATABASE_URL").unwrap();
        let (server_url, _) = url.rsplit_once('/').unwrap();
        let pool = PgPoolOptions::new()
            .max_connections(1)
            .connect(&format!(
                "{server_url}/{}_api_access",
                std::env::var("CRISOL_TEST_DATABASE_PREFIX")
                    .unwrap_or_else(|_| "crisol_test".to_owned())
            ))
            .await
            .unwrap();
        let registry =
            Arc::new(RegistryBuilder::build(&[&BaseModule], &["base".to_owned()]).unwrap());
        let mut environment = Environment::begin(registry, &pool).await.unwrap();
        Authenticator::set_password(&mut environment, "ana", "ana-password")
            .await
            .unwrap();
        environment.commit().await.unwrap();
    }
    let ana = server.login("ana", "ana-password").await;
    let (_, menus, _) = server
        .call("GET", "/api/v1/menus", Some(&ana), json!(null))
        .await;
    let names: Vec<&str> = menus
        .as_array()
        .unwrap()
        .iter()
        .filter_map(|menu| menu["name"].as_str())
        .collect();
    assert_eq!(names, ["Contactos"]);
    let (status, body, _) = server
        .call(
            "POST",
            &format!("{models}/res.currency/create"),
            Some(&ana),
            json!({ "values": { "name": "BTC", "symbol": "B" } }),
        )
        .await;
    assert_eq!(
        (status, body["error"]["code"].as_str()),
        (StatusCode::FORBIDDEN, Some("access_denied"))
    );
    let (status, _, _) = server
        .call(
            "POST",
            &format!("{models}/res.partner/create"),
            Some(&ana),
            json!({ "values": { "name": "Cliente de Ana" } }),
        )
        .await;
    assert_eq!(status, StatusCode::OK);
}

#[tokio::test]
async fn views_are_resolved_or_generated() {
    let server = TestServer::start("api_views").await;
    let cookie = server.login("admin", "admin-password").await;
    let (_, form, _) = server
        .call(
            "GET",
            "/api/v1/models/res.partner/views/form",
            Some(&cookie),
            json!(null),
        )
        .await;
    assert_eq!(form["xml_id"], "base.view_partner_form");
    assert_eq!(form["arch"]["tag"], "form");
    assert_eq!(
        form["arch"]["attrs"]["string"], "Contacto",
        "views are translated term by term in the user's language"
    );
    let (_, generated, _) = server
        .call(
            "GET",
            "/api/v1/models/res.country/views/form",
            Some(&cookie),
            json!(null),
        )
        .await;
    assert_eq!(generated["xml_id"], Value::Null);
    assert_eq!(generated["arch"]["children"][0]["tag"], "sheet");
    let (status, _, _) = server
        .call(
            "GET",
            "/api/v1/models/res.partner/views/gantt",
            Some(&cookie),
            json!(null),
        )
        .await;
    assert_eq!(status, StatusCode::NOT_FOUND);
}

#[tokio::test]
async fn read_group_and_history_with_old_and_new_values() {
    let server = TestServer::start("api_group_history").await;
    let cookie = server.login("admin", "admin-password").await;
    let peru = server.country(&cookie, "PE").await;
    let united_states = server.country(&cookie, "US").await;
    let models = "/api/v1/models";
    for (name, city) in [
        ("Acme", "Lima"),
        ("Beta", "Lima"),
        ("Gamma", "Cusco"),
        ("Delta", ""),
    ] {
        let mut values = json!({ "name": name, "country_id": peru });
        if !city.is_empty() {
            values["city"] = json!(city);
        }
        server
            .call(
                "POST",
                &format!("{models}/res.partner/create"),
                Some(&cookie),
                json!({ "values": values }),
            )
            .await;
    }
    let (status, grouped, _) = server
        .call("POST", &format!("{models}/res.partner/read_group"), Some(&cookie), json!({ "domain": [["name", "in", ["Acme", "Beta", "Gamma", "Delta"]]], "groupby": "city" }))
        .await;
    assert_eq!(status, StatusCode::OK, "{grouped}");
    let labels: Vec<(&str, i64)> = grouped["groups"]
        .as_array()
        .unwrap()
        .iter()
        .map(|group| {
            (
                group["label"].as_str().unwrap(),
                group["count"].as_i64().unwrap(),
            )
        })
        .collect();
    assert_eq!(labels, [("Cusco", 1), ("Lima", 2), ("Sin valor", 1)]);
    assert_eq!(
        grouped["groups"][1]["domain"],
        json!([["city", "=", "Lima"]])
    );
    assert_eq!(grouped["totals"]["count"], 4);
    let (_, by_country, _) = server
        .call(
            "POST",
            &format!("{models}/res.partner/read_group"),
            Some(&cookie),
            json!({ "domain": [["name", "=", "Acme"]], "groupby": "country_id" }),
        )
        .await;
    assert_eq!(by_country["groups"][0]["value"], json!([peru, "Perú"]));

    let (_, found, _) = server
        .call(
            "POST",
            &format!("{models}/res.partner/search_read"),
            Some(&cookie),
            json!({ "domain": [["name", "=", "Acme"]], "fields": ["name"] }),
        )
        .await;
    let id = found["records"][0]["id"].as_i64().unwrap();
    server.call("POST", &format!("{models}/res.partner/write"), Some(&cookie), json!({ "ids": [id], "values": { "city": "Arequipa", "country_id": united_states, "is_company": true } })).await;
    server
        .call(
            "POST",
            &format!("{models}/res.partner/write"),
            Some(&cookie),
            json!({ "ids": [id], "values": { "city": "Arequipa" } }),
        )
        .await;
    let (status, history, _) = server
        .call(
            "POST",
            &format!("{models}/res.partner/history"),
            Some(&cookie),
            json!({ "id": id }),
        )
        .await;
    assert_eq!(status, StatusCode::OK, "{history}");
    let entries = history["entries"].as_array().unwrap();
    assert_eq!(
        entries.len(),
        2,
        "the second write changed nothing and is not recorded: {history}"
    );
    assert_eq!(entries[0]["operation"], "write");
    assert_eq!(entries[0]["user"], json!([1, "Administrator"]));
    let changes = entries[0]["changes"].as_array().unwrap();
    let city = changes
        .iter()
        .find(|change| change["field"] == "city")
        .unwrap();
    assert_eq!(
        (
            city["label"].as_str(),
            city["old"].as_str(),
            city["new"].as_str()
        ),
        (Some("Ciudad"), Some("Lima"), Some("Arequipa"))
    );
    let country = changes
        .iter()
        .find(|change| change["field"] == "country_id")
        .unwrap();
    assert_eq!(
        (country["old"].as_str(), country["new"].as_str()),
        (Some("Perú"), Some("Estados Unidos"))
    );
    let company = changes
        .iter()
        .find(|change| change["field"] == "is_company")
        .unwrap();
    assert_eq!(
        (company["old"].as_str(), company["new"].as_str()),
        (Some("No"), Some("Sí"))
    );
    assert_eq!(entries[1]["operation"], "create");

    let (_, menus, _) = server
        .call("GET", "/api/v1/menus", Some(&cookie), json!(null))
        .await;
    assert_eq!(menus[0]["icon"], "users");
    assert_eq!(menus[0]["children"][0]["icon"], Value::Null);
}

#[tokio::test]
async fn activating_a_language_loads_the_terms_of_every_module() {
    let server = TestServer::start("api_language").await;
    let cookie = server.login("admin", "admin-password").await;
    let peru = server.country(&cookie, "PE").await;
    let models = "/api/v1/models";
    let (_, languages, _) = server
        .call(
            "POST",
            &format!("{models}/res.lang/search_read"),
            Some(&cookie),
            json!({ "domain": [["code", "=", "es_MX"], ["active", "=", false]], "fields": ["code"] }),
        )
        .await;
    let mexican = languages["records"][0]["id"]
        .as_i64()
        .expect("es_MX is inactive");
    let (status, _, _) = server
        .call(
            "POST",
            &format!("{models}/res.lang/write"),
            Some(&cookie),
            json!({ "ids": [mexican], "values": { "active": true } }),
        )
        .await;
    assert_eq!(status, StatusCode::OK);
    let (status, _, _) = server
        .call(
            "POST",
            &format!("{models}/res.users/write"),
            Some(&cookie),
            json!({ "ids": [1], "values": { "lang": "es_MX" } }),
        )
        .await;
    assert_eq!(status, StatusCode::OK);
    let (_, found, _) = server
        .call(
            "POST",
            &format!("{models}/res.country/read"),
            Some(&cookie),
            json!({ "ids": [peru], "fields": ["name"] }),
        )
        .await;
    assert_eq!(found["records"][0]["name"], "Perú");
    let (_, fields, _) = server
        .call(
            "GET",
            &format!("{models}/res.currency.rate/fields"),
            Some(&cookie),
            json!(null),
        )
        .await;
    let (_, country_fields, _) = server
        .call(
            "GET",
            &format!("{models}/res.country/fields"),
            Some(&cookie),
            json!(null),
        )
        .await;
    assert_eq!(
        country_fields["name_position"]["selection"][0],
        json!(["before", "Antes de la dirección"]),
        "selection labels are ir.model.fields.selection records"
    );
    assert_eq!(
        fields["company_id"]["help"],
        "Compañía que usa la tasa; vacío significa todas las compañías",
        "es_MX reads es.po, then es_419.po"
    );
}

#[tokio::test]
async fn actions_expose_their_path_and_external_identifier() {
    let server = TestServer::start("api_action_paths").await;
    let cookie = server.login("admin", "admin-password").await;
    let (_, menus, _) = server
        .call("GET", "/api/v1/menus", Some(&cookie), json!(null))
        .await;
    let contacts = &menus[0]["children"][0]["action"];
    assert_eq!(contacts["path"], "contacts");
    assert_eq!(contacts["xml_id"], "base.action_partners");

    let (status, actions, _) = server
        .call("GET", "/api/v1/actions", Some(&cookie), json!(null))
        .await;
    assert_eq!(status, StatusCode::OK);
    let sequences = actions
        .as_array()
        .unwrap()
        .iter()
        .find(|action| action["xml_id"] == "base.action_sequences")
        .expect("sequences action");
    assert_eq!(
        (&sequences["path"], &sequences["model"]),
        (&json!("sequences"), &json!("ir.sequence"))
    );

    let (status, body, _) = server
        .call(
            "POST",
            "/api/v1/models/ir.actions.act_window/create",
            Some(&cookie),
            json!({ "values": { "name": "Partners", "res_model": "res.partner", "path": "new" } }),
        )
        .await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
    assert_eq!(
        body["error"]["message"], "'new' está reservado y no se puede usar como ruta.",
        "constraint messages reach the user in their language"
    );
}
