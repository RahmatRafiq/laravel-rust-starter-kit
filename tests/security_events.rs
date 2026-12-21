use app::jobs::RecordSecurityEvent;
use app::mail::SecuritySpikeAlert;
use app::models::{Permission, Role, SecurityEvent, User};
use app::seeders;
use laravel::model::create;
use laravel::testing::prelude::*;
use laravel::{mail, queue};

#[laravel::test]
async fn guests_and_regular_users_cannot_view_security_events(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.get("/security").await.assert_redirect_to("/login");

    app.get("/security").acting_as(&user).await.assert_forbidden();

    let denied = SecurityEvent::first_where(SecurityEvent::event.eq(SecurityEvent::AUTHZ_DENIED))
        .await?
        .expect("authz.denied event recorded");
    assert_eq!(denied.user_id, Some(user.id));
    assert_eq!(denied.subject.as_deref(), Some("GET /security"));

    Ok(())
}

#[laravel::test]
async fn users_with_security_view_permission_can_view_and_filter_security_events(
    app: Application,
) -> laravel::Result<()> {
    let view_perm = create!(Permission {
        name: Permission::SECURITY_VIEW,
    })
    .await?;
    let auditor_role = create!(Role { name: "auditor" }).await?;
    auditor_role.permissions().attach(&view_perm).await?;

    let auditor = User::factory().create().await?;
    auditor.roles().attach(&auditor_role).await?;
    let other = User::factory().create().await?;

    let base_time = laravel::now();
    create!(SecurityEvent::factory() {
        event: SecurityEvent::AUTH_LOGIN_SUCCESS,
        user_id: Some(auditor.id),
        subject: Some(auditor.email.clone()),
        created_at: base_time.minus(5.days()).timestamp(),
    })
    .await?;
    create!(SecurityEvent::factory() {
        event: SecurityEvent::AUTHZ_DENIED,
        user_id: Some(other.id),
        subject: Some("GET /roles".to_owned()),
        created_at: base_time.minus(1.days()).timestamp(),
    })
    .await?;
    create!(SecurityEvent::factory() {
        event: SecurityEvent::ROLE_ASSIGNED,
        user_id: Some(auditor.id),
        target_user_id: Some(other.id),
        subject: Some(other.email.clone()),
        created_at: base_time.timestamp(),
    })
    .await?;

    app.get("/security")
        .acting_as(&auditor)
        .await
        .assert_ok()
        .assert_inertia()
        .component("security/Index")
        .equals("auth.permissions.security.view", true)
        .equals("events.total", 3);

    app.get(format!("/security?event={}", SecurityEvent::AUTHZ_DENIED))
        .acting_as(&auditor)
        .await
        .assert_ok()
        .assert_inertia()
        .equals("events.total", 1)
        .equals("events.data.0.event", SecurityEvent::AUTHZ_DENIED);

    app.get(format!("/security?user={}", other.id))
        .acting_as(&auditor)
        .await
        .assert_ok()
        .assert_inertia()
        .equals("events.total", 2);

    let from_date = base_time.minus(2.days()).date().to_string();
    let to_date = base_time.minus(1.days()).date().to_string();
    app.get(format!("/security?from={from_date}&to={to_date}"))
        .acting_as(&auditor)
        .await
        .assert_ok()
        .assert_inertia()
        .equals("events.total", 1)
        .equals("events.data.0.event", SecurityEvent::AUTHZ_DENIED);

    Ok(())
}

#[laravel::test]
async fn auth_events_record_login_success_failure_and_rate_limiting_without_leaking_passwords(
    app: Application,
) -> laravel::Result<()> {
    let user = create!(User::factory() { password: "super-secret-password" }).await?;

    app.post("/login")
        .form([("email", user.email.as_str()), ("password", "super-secret-password")])
        .await
        .assert_redirect_to("/dashboard");

    let success = SecurityEvent::first_where(SecurityEvent::event.eq(SecurityEvent::AUTH_LOGIN_SUCCESS))
        .await?
        .expect("login success event recorded");
    assert_eq!(success.user_id, Some(user.id));
    assert_eq!(success.subject.as_deref(), Some(user.email.as_str()));
    assert!(!success.metadata.to_string().contains("super-secret-password"));

    for _ in 0..5 {
        app.post("/login")
            .form([("email", user.email.as_str()), ("password", "wrong-pass-attempt")])
            .await
            .assert_invalid(&["email"]);
    }

    let failed = SecurityEvent::query()
        .filter(SecurityEvent::event.eq(SecurityEvent::AUTH_LOGIN_FAILED))
        .get()
        .await?;
    assert_eq!(failed.len(), 5);
    assert!(!failed[0].metadata.to_string().contains("wrong-pass-attempt"));
    assert_eq!(failed[0].metadata["email"], json!(user.email));

    app.post("/login")
        .form([("email", user.email.as_str()), ("password", "super-secret-password")])
        .await
        .assert_too_many_requests();

    let limited = SecurityEvent::first_where(SecurityEvent::event.eq(SecurityEvent::AUTH_RATE_LIMITED))
        .await?
        .expect("rate limited event recorded");
    assert_eq!(limited.subject.as_deref(), Some(user.email.as_str()));
    assert!(!limited.metadata.to_string().contains("super-secret-password"));

    Ok(())
}

#[laravel::test]
async fn authorization_denials_are_recorded_from_a_single_middleware_hook(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let role = Role::factory().create().await?;

    // Handler authorize() denial
    app.get("/roles").acting_as(&user).await.assert_forbidden();

    // Form #[validate(authorize(...))] denial
    app.patch(format!("/roles/{}", role.id))
        .acting_as(&user)
        .json(json!({ "name": "hijacked", "permission_ids": [] }))
        .await
        .assert_forbidden();

    let denials = SecurityEvent::query()
        .filter(SecurityEvent::event.eq(SecurityEvent::AUTHZ_DENIED))
        .order_by(SecurityEvent::id.asc())
        .get()
        .await?;
    assert_eq!(denials.len(), 2);
    assert_eq!(denials[0].user_id, Some(user.id));
    assert_eq!(denials[0].subject.as_deref(), Some("GET /roles"));
    assert_eq!(denials[1].user_id, Some(user.id));
    assert_eq!(denials[1].subject.as_deref(), Some("PATCH /roles/{role}"));

    Ok(())
}

#[laravel::test]
async fn role_and_user_management_actions_record_security_events(app: Application) -> laravel::Result<()> {
    let _mail = mail::fake();
    let admin = User::factory().admin().create().await?;
    let perm_a = create!(Permission { name: "posts.publish" }).await?;
    let perm_b = create!(Permission { name: "posts.archive" }).await?;

    app.post("/users")
        .acting_as(&admin)
        .json(json!({
            "name": "New Member",
            "email": "new@example.com",
            "verified": true,
        }))
        .await
        .assert_redirect_to("/users");

    let target = User::first_where(User::email.eq("new@example.com"))
        .await?
        .expect("created user exists");

    let created_event = SecurityEvent::first_where(SecurityEvent::event.eq(SecurityEvent::USER_CREATED))
        .await?
        .expect("user.created event recorded");
    assert_eq!(created_event.user_id, Some(admin.id));
    assert_eq!(created_event.target_user_id, Some(target.id));
    assert_eq!(created_event.subject.as_deref(), Some("new@example.com"));

    app.post("/roles")
        .acting_as(&admin)
        .json(json!({
            "name": "editor",
            "permission_ids": [perm_a.id],
        }))
        .await
        .assert_redirect_to("/roles");

    let editor = Role::first_where(Role::name.eq("editor"))
        .await?
        .expect("editor role exists");

    app.patch(format!("/roles/{}", editor.id))
        .acting_as(&admin)
        .json(json!({
            "name": "editor",
            "permission_ids": [perm_b.id],
        }))
        .await
        .assert_redirect_to("/roles");

    let perm_events = SecurityEvent::query()
        .filter(SecurityEvent::event.eq(SecurityEvent::ROLE_PERMISSIONS_CHANGED))
        .order_by(SecurityEvent::id.asc())
        .get()
        .await?;
    assert_eq!(perm_events.len(), 2);
    assert_eq!(perm_events[0].metadata["permissions"], json!(["posts.publish"]));
    assert_eq!(
        perm_events[1].metadata["previous_permissions"],
        json!(["posts.publish"])
    );
    assert_eq!(perm_events[1].metadata["permissions"], json!(["posts.archive"]));

    app.put(format!("/users/{}/roles", target.id))
        .acting_as(&admin)
        .json(json!({ "role_ids": [editor.id] }))
        .await
        .assert_redirect();

    let role_event = SecurityEvent::first_where(SecurityEvent::event.eq(SecurityEvent::ROLE_ASSIGNED))
        .await?
        .expect("role.assigned event recorded");
    assert_eq!(role_event.user_id, Some(admin.id));
    assert_eq!(role_event.target_user_id, Some(target.id));
    assert_eq!(role_event.metadata["roles"], json!(["editor"]));

    app.delete(format!("/users/{}", target.id))
        .acting_as(&admin)
        .await
        .assert_redirect();

    let deleted_event = SecurityEvent::first_where(SecurityEvent::event.eq(SecurityEvent::USER_DELETED))
        .await?
        .expect("user.deleted event recorded");
    assert_eq!(deleted_event.user_id, Some(admin.id));
    assert_eq!(deleted_event.target_user_id, None);
    assert_eq!(deleted_event.metadata["deleted_user_id"], json!(target.id));
    assert_eq!(deleted_event.metadata["email"], json!("new@example.com"));

    Ok(())
}

#[laravel::test]
async fn record_security_event_job_sanitizes_sensitive_metadata_and_dispatches_to_queue(
    app: Application,
) -> laravel::Result<()> {
    let queue = queue::fake();

    SecurityEvent::record(SecurityEvent::AUTH_LOGIN_FAILED)
        .subject("user@example.com")
        .metadata(json!({
            "email": "user@example.com",
            "password": "leaked-password",
            "nested": {
                "api_token": "secret-token",
                "safe_field": "kept",
            },
            "body": "raw request body",
        }))
        .dispatch()
        .await?;

    queue.assert_pushed_where::<RecordSecurityEvent>(|job| {
        job.event == SecurityEvent::AUTH_LOGIN_FAILED
            && job.metadata.get("email") == Some(&json!("user@example.com"))
            && job.metadata.get("password").is_none()
            && job.metadata.get("body").is_none()
            && job.metadata["nested"].get("api_token").is_none()
            && job.metadata["nested"].get("safe_field") == Some(&json!("kept"))
    });

    drop(queue);

    // Direct job execution also strips sensitive keys as defense-in-depth.
    app.job(RecordSecurityEvent {
        event: SecurityEvent::AUTHZ_DENIED.to_owned(),
        severity: None,
        user_id: None,
        target_user_id: None,
        subject: Some("GET /secret".to_owned()),
        ip: Some("127.0.0.1".to_owned()),
        user_agent: Some("tester".to_owned()),
        metadata: json!({
            "reason": "Forbidden",
            "client_secret": "do-not-store",
            "access_token": "do-not-store",
        }),
        created_at: laravel::now().timestamp(),
    })
    .await
    .assert_succeeded();

    let stored = SecurityEvent::first_where(SecurityEvent::event.eq(SecurityEvent::AUTHZ_DENIED))
        .await?
        .expect("event persisted");
    assert_eq!(stored.metadata["reason"], json!("Forbidden"));
    assert!(stored.metadata.get("client_secret").is_none());
    assert!(stored.metadata.get("access_token").is_none());

    Ok(())
}

#[laravel::test]
async fn spike_detection_emails_admins_once_per_window_and_pruning_removes_old_events(
    app: Application,
) -> laravel::Result<()> {
    let mail = mail::fake();
    let admin = User::factory().admin().create().await?;

    for _ in 0..20 {
        create!(SecurityEvent::factory() {
            event: SecurityEvent::AUTH_LOGIN_FAILED,
            created_at: laravel::now().timestamp(),
        })
        .await?;
    }

    assert_eq!(app::console::detect_security_spikes().await?, 1);
    mail.assert_queued_to::<SecuritySpikeAlert>(&admin.email);
    mail.assert_queued_times::<SecuritySpikeAlert>(1);

    // Immediate second run inside the same window is deduplicated by cache cooldown.
    assert_eq!(app::console::detect_security_spikes().await?, 0);
    mail.assert_queued_times::<SecuritySpikeAlert>(1);

    // Once past retention window, pruning deletes only events older than 90 days.
    app.travel(89.days());
    let fresh = create!(SecurityEvent::factory() {
        event: SecurityEvent::AUTH_LOGIN_SUCCESS,
        created_at: laravel::now().timestamp(),
    })
    .await?;
    assert_eq!(app::console::prune_security_events().await?, 0);

    app.travel(2.days());
    assert_eq!(app::console::prune_security_events().await?, 20);
    app.assert_model_exists(&fresh).await;

    Ok(())
}

#[laravel::test]
async fn record_security_event_job_handles_deleted_user_foreign_keys_gracefully(
    app: Application,
) -> laravel::Result<()> {
    app.job(RecordSecurityEvent {
        event: SecurityEvent::USER_DELETED.to_owned(),
        severity: None,
        user_id: Some(999_999),
        target_user_id: Some(888_888),
        subject: Some("gone@example.com".to_owned()),
        ip: Some("127.0.0.1".to_owned()),
        user_agent: Some("tester".to_owned()),
        metadata: json!({ "reason": "cleanup" }),
        created_at: laravel::now().timestamp(),
    })
    .await
    .assert_succeeded();

    let stored = SecurityEvent::first_where(SecurityEvent::event.eq(SecurityEvent::USER_DELETED))
        .await?
        .expect("event persisted despite deleted user IDs");
    assert_eq!(stored.user_id, None);
    assert_eq!(stored.target_user_id, None);
    assert_eq!(stored.metadata["original_user_id"], json!(999_999));
    assert_eq!(stored.metadata["original_target_user_id"], json!(888_888));
    assert_eq!(stored.metadata["reason"], json!("cleanup"));

    Ok(())
}

#[laravel::test]
async fn security_events_page_handles_max_date_filter_without_error(app: Application) -> laravel::Result<()> {
    let admin = User::factory().admin().create().await?;

    app.get("/security?to=9999-12-31")
        .acting_as(&admin)
        .await
        .assert_ok()
        .assert_inertia()
        .component("security/Index");

    Ok(())
}

#[laravel::test]
async fn record_security_event_assigns_default_severity_and_supports_override(
    _app: Application,
) -> laravel::Result<()> {
    let cases = [
        (
            SecurityEvent::ROLE_PERMISSIONS_CHANGED,
            SecurityEvent::SEVERITY_CRITICAL,
        ),
        (SecurityEvent::AUTHZ_DENIED, SecurityEvent::SEVERITY_HIGH),
        (SecurityEvent::AUTH_LOGIN_FAILED, SecurityEvent::SEVERITY_WARNING),
        (SecurityEvent::AUTH_LOGIN_SUCCESS, SecurityEvent::SEVERITY_INFO),
    ];

    for (event, expected_severity) in cases {
        SecurityEvent::record(event).dispatch().await?;

        let stored = SecurityEvent::first_where(SecurityEvent::event.eq(event))
            .await?
            .expect("event persisted");
        assert_eq!(stored.severity, expected_severity, "default severity for {event}");
    }

    SecurityEvent::record(SecurityEvent::AUTH_LOGIN_SUCCESS)
        .severity(SecurityEvent::SEVERITY_CRITICAL)
        .subject("vip-login")
        .dispatch()
        .await?;

    let overridden = SecurityEvent::first_where(SecurityEvent::subject.eq("vip-login"))
        .await?
        .expect("overridden event persisted");
    assert_eq!(overridden.severity, SecurityEvent::SEVERITY_CRITICAL);

    Ok(())
}

#[laravel::test]
async fn security_events_page_filters_by_severity_and_computes_24h_summary(app: Application) -> laravel::Result<()> {
    let admin = User::factory().admin().create().await?;
    let now = laravel::now();

    create!(SecurityEvent::factory() {
        event: SecurityEvent::ROLE_PERMISSIONS_CHANGED,
        severity: SecurityEvent::SEVERITY_CRITICAL,
        created_at: now.minus(1.hours()).timestamp(),
    })
    .await?;
    create!(SecurityEvent::factory() {
        event: SecurityEvent::AUTHZ_DENIED,
        severity: SecurityEvent::SEVERITY_HIGH,
        created_at: now.minus(2.hours()).timestamp(),
    })
    .await?;
    create!(SecurityEvent::factory() {
        event: SecurityEvent::AUTH_LOGIN_FAILED,
        severity: SecurityEvent::SEVERITY_WARNING,
        created_at: now.minus(3.hours()).timestamp(),
    })
    .await?;
    create!(SecurityEvent::factory() {
        event: SecurityEvent::AUTH_LOGIN_SUCCESS,
        severity: SecurityEvent::SEVERITY_INFO,
        created_at: now.minus(4.hours()).timestamp(),
    })
    .await?;
    // Older than 24h: included in table total, excluded from 24h summary cards.
    create!(SecurityEvent::factory() {
        event: SecurityEvent::AUTHZ_DENIED,
        severity: SecurityEvent::SEVERITY_HIGH,
        created_at: now.minus(2.days()).timestamp(),
    })
    .await?;

    app.get("/security")
        .acting_as(&admin)
        .await
        .assert_ok()
        .assert_inertia()
        .equals("events.total", 5)
        .equals("summary.total_24h", 4)
        .equals("summary.critical_high_24h", 2)
        .equals("summary.warning_24h", 1)
        .equals("summary.denied_24h", 1)
        .equals("can.manage", true)
        .has("severity_rules");

    app.get(format!("/security?severity={}", SecurityEvent::SEVERITY_HIGH))
        .acting_as(&admin)
        .await
        .assert_ok()
        .assert_inertia()
        .equals("events.total", 2)
        .equals("events.data.0.severity", SecurityEvent::SEVERITY_HIGH);

    Ok(())
}

#[laravel::test]
async fn admin_can_update_and_reset_severity_rules_with_audit_trail(app: Application) -> laravel::Result<()> {
    let admin = User::factory().admin().create().await?;

    app.put("/security/severities")
        .acting_as(&admin)
        .json(json!({
            "rules": [
                { "event": SecurityEvent::AUTH_LOGIN_FAILED, "severity": SecurityEvent::SEVERITY_CRITICAL },
                { "event": SecurityEvent::AUTH_LOGIN_SUCCESS, "severity": SecurityEvent::SEVERITY_WARNING },
            ]
        }))
        .await
        .assert_redirect_to("/security");

    let audit = SecurityEvent::first_where(SecurityEvent::event.eq(SecurityEvent::SECURITY_SEVERITY_CHANGED))
        .await?
        .expect("severity change audit event recorded");
    assert_eq!(audit.user_id, Some(admin.id));
    assert_eq!(audit.severity, SecurityEvent::SEVERITY_HIGH);
    assert_eq!(audit.metadata["changes"].as_array().map(Vec::len), Some(2));

    // Subsequent events automatically use the configured override.
    SecurityEvent::record(SecurityEvent::AUTH_LOGIN_FAILED)
        .subject("after-rule-update")
        .dispatch()
        .await?;

    let updated = SecurityEvent::first_where(SecurityEvent::subject.eq("after-rule-update"))
        .await?
        .expect("event after rule update persisted");
    assert_eq!(updated.severity, SecurityEvent::SEVERITY_CRITICAL);

    app.delete("/security/severities")
        .acting_as(&admin)
        .await
        .assert_redirect_to("/security");

    SecurityEvent::record(SecurityEvent::AUTH_LOGIN_FAILED)
        .subject("after-rule-reset")
        .dispatch()
        .await?;

    let reset_event = SecurityEvent::first_where(SecurityEvent::subject.eq("after-rule-reset"))
        .await?
        .expect("event after rule reset persisted");
    assert_eq!(reset_event.severity, SecurityEvent::SEVERITY_WARNING);

    let reset_audits = SecurityEvent::query()
        .filter(SecurityEvent::event.eq(SecurityEvent::SECURITY_SEVERITY_CHANGED))
        .order_by(SecurityEvent::id.asc())
        .get()
        .await?;
    assert_eq!(reset_audits.len(), 2);
    assert_eq!(reset_audits[1].metadata["reset_to_defaults"], json!(true));

    Ok(())
}

#[laravel::test]
async fn severity_rule_updates_reject_unknown_events_and_invalid_severities(app: Application) -> laravel::Result<()> {
    let admin = User::factory().admin().create().await?;

    app.put("/security/severities")
        .acting_as(&admin)
        .json(json!({
            "rules": [
                { "event": "unknown.event", "severity": "high" }
            ]
        }))
        .await
        .assert_invalid(&["rules.0.event"]);

    app.put("/security/severities")
        .acting_as(&admin)
        .json(json!({
            "rules": [
                { "event": SecurityEvent::AUTH_LOGIN_FAILED, "severity": "catastrophic" }
            ]
        }))
        .await
        .assert_invalid(&["rules.0.severity"]);

    Ok(())
}

#[laravel::test]
async fn security_view_only_users_cannot_manage_severity_rules(app: Application) -> laravel::Result<()> {
    let view_perm = create!(Permission {
        name: Permission::SECURITY_VIEW,
    })
    .await?;
    let auditor_role = create!(Role { name: "auditor" }).await?;
    auditor_role.permissions().attach(&view_perm).await?;

    let auditor = User::factory().create().await?;
    auditor.roles().attach(&auditor_role).await?;

    app.get("/security")
        .acting_as(&auditor)
        .await
        .assert_ok()
        .assert_inertia()
        .equals("auth.permissions.security.view", true)
        .equals("auth.permissions.security.manage", false)
        .equals("can.manage", false);

    app.put("/security/severities")
        .acting_as(&auditor)
        .json(json!({
            "rules": [
                { "event": SecurityEvent::AUTH_LOGIN_FAILED, "severity": "critical" }
            ]
        }))
        .await
        .assert_forbidden();

    app.delete("/security/severities")
        .acting_as(&auditor)
        .await
        .assert_forbidden();

    let denials = SecurityEvent::query()
        .filter(SecurityEvent::event.eq(SecurityEvent::AUTHZ_DENIED))
        .get()
        .await?;
    assert_eq!(denials.len(), 2);

    Ok(())
}

#[laravel::test]
async fn database_seeder_populates_demo_security_events_idempotently(app: Application) -> laravel::Result<()> {
    app.seed(seeders::database).await;

    let initial_count = SecurityEvent::query().count().await?;
    assert!(initial_count > 0, "seeder should populate demo security events");

    for severity in SecurityEvent::SEVERITIES {
        let has_level = SecurityEvent::query()
            .filter(SecurityEvent::severity.eq(*severity))
            .exists()
            .await?;
        assert!(has_level, "expected at least one seeded event with severity {severity}");
    }

    app.seed(seeders::database).await;
    assert_eq!(
        SecurityEvent::query().count().await?,
        initial_count,
        "re-running database seeder should not duplicate security events"
    );

    Ok(())
}
