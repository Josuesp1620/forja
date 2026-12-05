mod support;

use chrono::{Duration, Utc};
use crisol_core::{Domain, FieldValues, Value};
use crisol_orm::{OrmError, SearchOptions};
use support::PermissionFixture;

#[tokio::test]
async fn grants_are_ored_restrictions_and_prohibitions_always_win() {
    let fixture = PermissionFixture::create("permissions_combination").await;
    let mut admin = fixture.superuser().await;
    let lima_role = fixture.role(&mut admin, "Lima").await;
    let cusco_role = fixture.role(&mut admin, "Cusco").await;
    let ana = fixture
        .user(&mut admin, "ana", vec![lima_role, cusco_role])
        .await;
    let partners = fixture
        .partners(&mut admin, &["Lima", "Cusco", "Tacna", "Lima"])
        .await;
    admin
        .browse("res.partner", vec![partners[3]])
        .write(&mut admin, FieldValues::new().with("name", "Secret Lima"))
        .await
        .unwrap();
    for (role, city) in [(lima_role, "Lima"), (cusco_role, "Cusco")] {
        fixture
            .grant(
                &mut admin,
                FieldValues::new()
                    .with("model", "res.partner")
                    .with("group_id", role)
                    .with("operations", "read")
                    .with("domain", format!("[[\"city\", \"=\", \"{city}\"]]")),
            )
            .await;
    }
    admin.commit().await.unwrap();

    let mut environment = fixture.as_user(ana).await;
    let mut expected = vec![partners[0], partners[1], partners[3]];
    expected.sort();
    assert_eq!(
        fixture.visible_partners(&mut environment, &partners).await,
        expected,
        "grants are ORed"
    );
    assert!(matches!(
        environment
            .browse("res.partner", vec![partners[0]])
            .write(&mut environment, FieldValues::new().with("city", "Puno"))
            .await,
        Err(OrmError::OperationDenied { .. })
    ));
    drop(environment);

    let mut admin = fixture.superuser().await;
    fixture
        .grant(
            &mut admin,
            FieldValues::new()
                .with("model", "res.partner")
                .with("effect", "restrict")
                .with("operations", "read")
                .with("domain", "[[\"name\", \"not ilike\", \"secret\"]]"),
        )
        .await;
    fixture
        .grant(
            &mut admin,
            FieldValues::new()
                .with("model", "res.partner")
                .with("effect", "deny")
                .with("user_id", ana)
                .with("operations", "read")
                .with("domain", "[[\"city\", \"=\", \"Cusco\"]]"),
        )
        .await;
    admin.commit().await.unwrap();
    let mut environment = fixture.as_user(ana).await;
    assert_eq!(
        fixture.visible_partners(&mut environment, &partners).await,
        vec![partners[0]],
        "the restriction and the prohibition remove records any grant gives"
    );
    let denied = environment
        .browse("res.partner", vec![partners[1]])
        .read(&mut environment, &["name"])
        .await
        .unwrap_err();
    assert!(matches!(denied, OrmError::AccessDenied { .. }), "{denied}");

    let mut admin = fixture.superuser().await;
    fixture
        .grant(
            &mut admin,
            FieldValues::new()
                .with("model", "res.partner")
                .with("effect", "deny")
                .with("group_id", lima_role)
                .with("operations", "read"),
        )
        .await;
    admin.commit().await.unwrap();
    let mut environment = fixture.as_user(ana).await;
    assert!(matches!(
        environment
            .search("res.partner", &Domain::all(), &SearchOptions::new())
            .await,
        Err(OrmError::OperationDenied { .. })
    ));
}

#[tokio::test]
async fn scopes_company_own_team_shared_and_related() {
    let fixture = PermissionFixture::create("permissions_scopes").await;
    let mut admin = fixture.superuser().await;
    let role = fixture.role(&mut admin, "Seller").await;
    let ana = fixture.user(&mut admin, "ana", vec![role]).await;
    let luis = fixture.user(&mut admin, "luis", vec![role]).await;
    let rosa = fixture.user(&mut admin, "rosa", vec![role]).await;
    let other_company = admin
        .create(
            "res.company",
            vec![
                FieldValues::new()
                    .with("name", "Other")
                    .with("currency_id", 1),
            ],
        )
        .await
        .unwrap()
        .ids()[0];
    let mine = admin
        .create("res.partner", vec![FieldValues::new().with("name", "Mine")])
        .await
        .unwrap()
        .ids()[0];
    admin.commit().await.unwrap();
    let mut created = Vec::new();
    for user in [ana, luis, rosa] {
        let mut environment = fixture.superuser().await.with_user(user);
        created.push(
            environment
                .create(
                    "res.partner",
                    vec![
                        FieldValues::new()
                            .with("name", format!("By {user}"))
                            .with("company_id", 1),
                    ],
                )
                .await
                .unwrap()
                .ids()[0],
        );
        environment.commit().await.unwrap();
    }
    let mut admin = fixture.superuser().await;
    let elsewhere = admin
        .create(
            "res.partner",
            vec![
                FieldValues::new()
                    .with("name", "Elsewhere")
                    .with("company_id", other_company),
            ],
        )
        .await
        .unwrap()
        .ids()[0];
    let child = admin
        .create(
            "res.partner",
            vec![
                FieldValues::new()
                    .with("name", "Contact of Ana's")
                    .with("parent_id", created[0]),
            ],
        )
        .await
        .unwrap()
        .ids()[0];
    let all: Vec<i64> = [created.clone(), vec![mine, elsewhere, child]].concat();
    let grant = fixture
        .grant(
            &mut admin,
            FieldValues::new()
                .with("model", "res.partner")
                .with("group_id", role)
                .with("operations", "read")
                .with("scope", "own"),
        )
        .await;
    admin.commit().await.unwrap();

    let mut environment = fixture.as_user(ana).await;
    assert_eq!(
        fixture.visible_partners(&mut environment, &all).await,
        vec![created[0]],
        "own"
    );
    drop(environment);

    let mut admin = fixture.superuser().await;
    admin
        .create(
            "crisol.team",
            vec![
                FieldValues::new()
                    .with("name", "North")
                    .with("leader_id", ana)
                    .with("member_ids", Value::Ids(vec![luis])),
            ],
        )
        .await
        .unwrap();
    admin
        .browse("crisol.grant", vec![grant])
        .write(&mut admin, FieldValues::new().with("scope", "team"))
        .await
        .unwrap();
    admin.commit().await.unwrap();
    let mut environment = fixture.as_user(ana).await;
    assert_eq!(
        fixture.visible_partners(&mut environment, &all).await,
        vec![created[0], created[1]],
        "team"
    );
    drop(environment);

    let mut admin = fixture.superuser().await;
    admin
        .browse("crisol.grant", vec![grant])
        .write(&mut admin, FieldValues::new().with("scope", "shared"))
        .await
        .unwrap();
    admin
        .create(
            "crisol.share",
            vec![
                FieldValues::new()
                    .with("model", "res.partner")
                    .with("res_id", created[2])
                    .with("user_id", ana),
            ],
        )
        .await
        .unwrap();
    admin.commit().await.unwrap();
    let mut environment = fixture.as_user(ana).await;
    assert_eq!(
        fixture.visible_partners(&mut environment, &all).await,
        vec![created[2]],
        "shared"
    );
    drop(environment);

    let mut admin = fixture.superuser().await;
    admin
        .browse("crisol.grant", vec![grant])
        .write(&mut admin, FieldValues::new().with("scope", "company"))
        .await
        .unwrap();
    admin.commit().await.unwrap();
    let mut environment = fixture.as_user(ana).await;
    let mut expected: Vec<i64> = [created.clone(), vec![mine, child]].concat();
    expected.sort();
    assert_eq!(
        fixture.visible_partners(&mut environment, &all).await,
        expected,
        "company: current company or none"
    );
    drop(environment);

    let mut admin = fixture.superuser().await;
    admin
        .browse("crisol.grant", vec![grant])
        .write(&mut admin, FieldValues::new().with("scope", "own"))
        .await
        .unwrap();
    fixture
        .grant(
            &mut admin,
            FieldValues::new()
                .with("model", "res.partner")
                .with("group_id", role)
                .with("operations", "read")
                .with("scope", "related")
                .with("related_field", "parent_id"),
        )
        .await;
    admin.commit().await.unwrap();
    let mut environment = fixture.as_user(ana).await;
    assert_eq!(
        fixture.visible_partners(&mut environment, &all).await,
        vec![created[0], child],
        "related: the contact follows its company"
    );
}

#[tokio::test]
async fn field_access_hides_and_protects_fields_by_specificity() {
    let fixture = PermissionFixture::create("permissions_fields").await;
    let mut admin = fixture.superuser().await;
    let role = fixture.role(&mut admin, "Seller").await;
    let manager_role = fixture.role(&mut admin, "Manager").await;
    let ana = fixture.user(&mut admin, "ana", vec![role]).await;
    let boss = fixture
        .user(&mut admin, "boss", vec![role, manager_role])
        .await;
    let partner = fixture.partners(&mut admin, &["Lima"]).await[0];
    fixture
        .grant(
            &mut admin,
            FieldValues::new()
                .with("model", "res.partner")
                .with("group_id", role)
                .with("operations", "read,write"),
        )
        .await;
    for (field, level, subject) in [
        ("vat", "hidden", None),
        ("vat", "editable", Some(("group_id", manager_role))),
        ("city", "readonly", Some(("group_id", role))),
        ("city", "editable", Some(("group_id", manager_role))),
        ("city", "hidden", Some(("user_id", boss))),
    ] {
        let mut values = FieldValues::new()
            .with("model", "res.partner")
            .with("field", field)
            .with("level", level);
        if let Some((subject_field, id)) = subject {
            values = values.with(subject_field, id);
        }
        admin
            .create("crisol.field.access", vec![values])
            .await
            .unwrap();
    }
    admin.commit().await.unwrap();

    let mut environment = fixture.as_user(ana).await;
    let records = environment
        .browse("res.partner", vec![partner])
        .read(&mut environment, &["name", "vat", "city"])
        .await
        .unwrap();
    assert!(records[0].get("vat").is_none() && records[0].get("city").is_some());
    assert!(matches!(
        environment.browse("res.partner", vec![partner]).write(&mut environment, FieldValues::new().with("city", "Cusco")).await,
        Err(OrmError::FieldAccessDenied { ref field, .. }) if field == "city"
    ));
    environment
        .browse("res.partner", vec![partner])
        .write(&mut environment, FieldValues::new().with("name", "Renamed"))
        .await
        .unwrap();
    drop(environment);

    let mut environment = fixture.as_user(boss).await;
    let records = environment
        .browse("res.partner", vec![partner])
        .read(&mut environment, &[])
        .await
        .unwrap();
    assert!(
        records[0].get("vat").is_some(),
        "the role entry wins over everyone's"
    );
    assert!(
        records[0].get("city").is_none(),
        "the user's own entry wins over their roles'"
    );
}

#[tokio::test]
async fn named_actions_conditions_and_approvals() {
    let fixture = PermissionFixture::create("permissions_approvals").await;
    let mut admin = fixture.superuser().await;
    let seller = fixture.role(&mut admin, "Seller").await;
    let approver_role = fixture.role(&mut admin, "Approver").await;
    let user_role = fixture.reference(&mut admin, "base.group_user").await;
    let ana = fixture
        .user(&mut admin, "ana", vec![seller, user_role])
        .await;
    let boss = fixture
        .user(&mut admin, "boss", vec![approver_role, user_role])
        .await;
    let partner = fixture.partners(&mut admin, &["Lima"]).await[0];
    let grant = fixture
        .grant(
            &mut admin,
            FieldValues::new()
                .with("model", "res.partner")
                .with("group_id", seller)
                .with("operations", "read,write"),
        )
        .await;
    let condition = admin
        .create(
            "crisol.condition",
            vec![
                FieldValues::new()
                    .with("grant_id", grant)
                    .with("name", "Only Lima and Cusco without approval")
                    .with("operation", "write")
                    .with("rule", "[[\"city\", \"in\", [\"Lima\", \"Cusco\"]]]")
                    .with("otherwise", "approval")
                    .with("approver_group_id", approver_role),
            ],
        )
        .await
        .unwrap()
        .ids()[0];
    admin.commit().await.unwrap();

    let mut environment = fixture.as_user(ana).await;
    let records = environment.browse("res.partner", vec![partner]);
    records
        .write(&mut environment, FieldValues::new().with("city", "Cusco"))
        .await
        .unwrap();
    let asked = records
        .write(
            &mut environment,
            FieldValues::new().with("city", "Arequipa"),
        )
        .await
        .unwrap_err();
    match &asked {
        OrmError::ApprovalRequired {
            operation,
            ids,
            condition_ids,
            ..
        } => {
            assert_eq!(
                (operation.as_str(), ids.clone(), condition_ids.clone()),
                ("write", vec![partner], vec![condition])
            );
        }
        other => panic!("expected an approval, got {other}"),
    }
    drop(environment);

    let mut requester = fixture.superuser().await.with_user(ana);
    let approval = requester
        .create(
            "crisol.approval",
            vec![
                FieldValues::new()
                    .with("name", "Move to Arequipa")
                    .with("model", "res.partner")
                    .with("record_ids", Value::Json(serde_json::json!([partner])))
                    .with("operation", "write")
                    .with(
                        "payload",
                        Value::Json(serde_json::json!({ "city": "Arequipa" })),
                    )
                    .with("requested_by", ana)
                    .with("approver_group_id", approver_role),
            ],
        )
        .await
        .unwrap();
    requester.commit().await.unwrap();

    let mut environment = fixture.as_user(ana).await;
    assert!(
        matches!(
            approval
                .call(&mut environment, "action_approve", serde_json::Value::Null)
                .await,
            Err(OrmError::AccessDenied { .. })
        ),
        "the requester cannot approve"
    );
    drop(environment);
    let mut environment = fixture.as_user(boss).await;
    approval
        .call(&mut environment, "action_approve", serde_json::Value::Null)
        .await
        .unwrap();
    environment.commit().await.unwrap();
    let mut admin = fixture.superuser().await;
    let partner_values = admin
        .browse("res.partner", vec![partner])
        .read(&mut admin, &["city"])
        .await
        .unwrap();
    assert_eq!(
        partner_values[0].get("city"),
        Some(&Value::from("Arequipa")),
        "approving ran the write as the requester"
    );
    let state = approval.read(&mut admin, &["state"]).await.unwrap();
    assert_eq!(state[0].get("state"), Some(&Value::from("done")));
}

#[tokio::test]
async fn validity_windows_and_delegation() {
    let fixture = PermissionFixture::create("permissions_validity").await;
    let mut admin = fixture.superuser().await;
    let auditor = fixture.role(&mut admin, "Auditor").await;
    let ana = fixture.user(&mut admin, "ana", vec![auditor]).await;
    let luis = fixture.user(&mut admin, "luis", vec![]).await;
    let partners = fixture.partners(&mut admin, &["Lima"]).await;
    let today = Utc::now().date_naive();
    let grant = fixture
        .grant(
            &mut admin,
            FieldValues::new()
                .with("model", "res.partner")
                .with("group_id", auditor)
                .with("operations", "read")
                .with("date_to", Value::Date(today - Duration::days(1))),
        )
        .await;
    admin.commit().await.unwrap();
    let mut environment = fixture.as_user(ana).await;
    assert!(
        matches!(
            environment
                .search("res.partner", &Domain::all(), &SearchOptions::new())
                .await,
            Err(OrmError::OperationDenied { .. })
        ),
        "an expired permission gives nothing"
    );
    drop(environment);

    let mut admin = fixture.superuser().await;
    admin
        .browse("crisol.grant", vec![grant])
        .write(
            &mut admin,
            FieldValues::new().with("date_to", Value::Date(today)),
        )
        .await
        .unwrap();
    admin
        .create(
            "crisol.delegation",
            vec![
                FieldValues::new()
                    .with("delegator_id", ana)
                    .with("delegate_id", luis)
                    .with("date_from", Value::Date(today - Duration::days(1)))
                    .with("date_to", Value::Date(today + Duration::days(7))),
            ],
        )
        .await
        .unwrap();
    admin.commit().await.unwrap();
    let mut environment = fixture.as_user(luis).await;
    assert_eq!(
        fixture.visible_partners(&mut environment, &partners).await,
        partners,
        "the delegate acts with the delegator's roles"
    );
}

#[tokio::test]
async fn permission_changes_invalidate_the_cache_and_checks_keep_their_budget() {
    let fixture = PermissionFixture::create("permissions_cache").await;
    let mut admin = fixture.superuser().await;
    let role = fixture.role(&mut admin, "Seller").await;
    let manager = fixture
        .reference(&mut admin, "base.group_erp_manager")
        .await;
    let ana = fixture.user(&mut admin, "ana", vec![role]).await;
    let root = fixture.user(&mut admin, "root", vec![manager]).await;
    let partners = fixture.partners(&mut admin, &["Lima", "Cusco"]).await;
    let grant = fixture
        .grant(
            &mut admin,
            FieldValues::new()
                .with("model", "res.partner")
                .with("group_id", role)
                .with("operations", "read")
                .with("domain", "[[\"city\", \"=\", \"Lima\"]]"),
        )
        .await;
    admin.commit().await.unwrap();

    let mut environment = fixture.as_user(ana).await;
    assert_eq!(
        fixture.visible_partners(&mut environment, &partners).await,
        vec![partners[0]]
    );
    drop(environment);
    let mut environment = fixture.as_user(ana).await;
    let before = environment.query_count();
    fixture.visible_partners(&mut environment, &partners).await;
    assert_eq!(
        environment.query_count() - before,
        1,
        "a cached rule costs nothing but the search"
    );
    let before = environment.query_count();
    environment
        .browse("res.partner", vec![partners[0]])
        .read(&mut environment, &["name"])
        .await
        .unwrap();
    assert_eq!(environment.query_count() - before, 2, "one check, one read");
    drop(environment);

    let mut manager_environment = fixture.as_user(root).await;
    manager_environment
        .browse("crisol.grant", vec![grant])
        .write(
            &mut manager_environment,
            FieldValues::new().with("domain", "[[\"city\", \"=\", \"Cusco\"]]"),
        )
        .await
        .unwrap();
    let invalid = manager_environment
        .browse("crisol.grant", vec![grant])
        .write(
            &mut manager_environment,
            FieldValues::new().with("domain", "[[\"no_such_field\", \"=\", 1]]"),
        )
        .await;
    assert!(invalid.is_err(), "domains are validated when written");
    drop(manager_environment);

    let mut manager_environment = fixture.as_user(root).await;
    manager_environment
        .browse("crisol.grant", vec![grant])
        .write(
            &mut manager_environment,
            FieldValues::new().with("domain", "[[\"city\", \"=\", \"Cusco\"]]"),
        )
        .await
        .unwrap();
    manager_environment.commit().await.unwrap();
    let mut environment = fixture.as_user(ana).await;
    assert_eq!(
        fixture.visible_partners(&mut environment, &partners).await,
        vec![partners[1]],
        "the change is seen at once"
    );
}
