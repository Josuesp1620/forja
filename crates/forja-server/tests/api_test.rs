use std::sync::Arc;

use axum::Router;
use axum::body::Body;
use axum::http::{Request, StatusCode, header};
use forja_loader::{ModuleInstaller, Translator};
use forja_module_base::BaseModule;
use forja_orm::{Environment, Module, RegistryBuilder};
use forja_security::Authenticator;
use forja_server::{ForjaServer, ServerState};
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
        let admin = PgPoolOptions::new()
            .max_connections(1)
            .connect(&url)
            .await
            .unwrap();
        admin
            .execute(AssertSqlSafe(format!(
                "DROP DATABASE IF EXISTS forja_test_{name} WITH (FORCE)"
            )))
            .await
            .unwrap();
        admin
            .execute(AssertSqlSafe(format!("CREATE DATABASE forja_test_{name}")))
            .await
            .unwrap();
        let (server, _) = url.rsplit_once('/').unwrap();
        let pool = PgPoolOptions::new()
            .max_connections(4)
            .connect(&format!("{server}/forja_test_{name}"))
            .await
            .unwrap();
        let modules: Vec<&dyn Module> = vec![&BaseModule];
        let registry = Arc::new(RegistryBuilder::build(&modules, &["base".to_owned()]).unwrap());
        let mut environment = Environment::begin(registry.clone(), &pool).await.unwrap();
        ModuleInstaller::install(&mut environment, &modules)
            .await
            .unwrap();
        Authenticator::set_password(&mut environment, "admin", "admin-password")
            .await
            .unwrap();
        environment.commit().await.unwrap();
        let translator = Arc::new(Translator::from_modules(&modules, registry.module_order()));
        let state = ServerState {
            registry,
            pool,
            translator,
            secure_cookie: false,
        };
        Self {
            router: ForjaServer::router(state, None),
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
        "labels follow the user's language (es_PE -> es)"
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
            json!({ "values": { "name": "Acme", "country_id": 1 } }),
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
    assert_eq!(found["records"][0]["country_id"], json!([1, "Peru"]));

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
            json!({ "values": { "name": "Ana", "login": "ana", "company_id": 1, "company_ids": [1], "group_ids": [1] } }),
        )
        .await;
    assert_eq!(status, StatusCode::OK, "{created}");
    {
        let url = std::env::var("DATABASE_URL").unwrap();
        let (server_url, _) = url.rsplit_once('/').unwrap();
        let pool = PgPoolOptions::new()
            .max_connections(1)
            .connect(&format!("{server_url}/forja_test_api_access"))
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
