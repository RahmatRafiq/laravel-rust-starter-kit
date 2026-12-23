use app::jobs::RecordSecurityEvent;
use app::mail::SecuritySpikeAlert;
use app::models::{Permission, Role, SecurityEvent, SecurityEventKind, Severity, User};
use app::seeders;
use laravel::auth::ResetPasswordEmail;
use laravel::http::client::Attachment;
use laravel::model::create;
use laravel::testing::prelude::*;
use laravel::{mail, queue};

#[laravel::test]
async fn guests_and_regular_users_cannot_view_security_events(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.get("/security").await.assert_redirect_to("/login");

    app.get("/security").acting_as(&user).await.assert_forbidden();

    let denied = SecurityEvent::first_where(SecurityEvent::event.eq(SecurityEventKind::AuthzDenied.as_str()))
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
        event: SecurityEventKind::AuthLoginSucceeded.as_str(),
        user_id: Some(auditor.id),
        subject: Some(auditor.email.clone()),
        created_at: base_time.minus(5.days()).timestamp(),
    })
    .await?;
    create!(SecurityEvent::factory() {
        event: SecurityEventKind::AuthzDenied.as_str(),
        user_id: Some(other.id),
        subject: Some("GET /roles".to_owned()),
        created_at: base_time.minus(1.days()).timestamp(),
    })
    .await?;
    create!(SecurityEvent::factory() {
        event: SecurityEventKind::RoleAssigned.as_str(),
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

    app.get(format!("/security?event={}", SecurityEventKind::AuthzDenied.as_str()))
        .acting_as(&auditor)
        .await
        .assert_ok()
        .assert_inertia()
        .equals("events.total", 1)
        .equals("events.data.0.event", SecurityEventKind::AuthzDenied.as_str());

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
        .equals("events.data.0.event", SecurityEventKind::AuthzDenied.as_str());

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

    let success = SecurityEvent::first_where(SecurityEvent::event.eq(SecurityEventKind::AuthLoginSucceeded.as_str()))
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
        .filter(SecurityEvent::event.eq(SecurityEventKind::AuthLoginFailed.as_str()))
        .get()
        .await?;
    assert_eq!(failed.len(), 5);
    assert_eq!(failed[0].user_id, Some(user.id));
    assert!(!failed[0].metadata.to_string().contains("wrong-pass-attempt"));
    assert_eq!(failed[0].metadata["email"], json!(user.email));

    app.post("/login")
        .form([("email", user.email.as_str()), ("password", "super-secret-password")])
        .await
        .assert_invalid(&["email"])
        .assert_guest();

    let limited = SecurityEvent::first_where(SecurityEvent::event.eq(SecurityEventKind::AuthRateLimited.as_str()))
        .await?
        .expect("rate limited event recorded");
    assert_eq!(limited.subject.as_deref(), Some(user.email.as_str()));
    assert!(
        limited.metadata["retry_after_seconds"]
            .as_u64()
            .is_some_and(|seconds| seconds > 0)
    );
    assert!(!limited.metadata.to_string().contains("super-secret-password"));

    Ok(())
}

#[laravel::test]
async fn password_reset_flow_and_registration_are_recorded(app: Application) -> laravel::Result<()> {
    let mail = mail::fake();
    let user = User::factory().create().await?;
    let recorded = |kind: SecurityEventKind| {
        SecurityEvent::query()
            .filter(SecurityEvent::event.eq(kind.as_str()))
            .get()
    };

    app.post("/forgot-password")
        .form([("email", user.email.as_str())])
        .await
        .assert_redirect();

    let requested = recorded(SecurityEventKind::AuthPasswordResetRequested).await?;
    assert_eq!(requested.len(), 1);
    assert_eq!(requested[0].user_id, None);
    assert_eq!(requested[0].subject.as_deref(), Some(user.email.as_str()));
    assert_eq!(requested[0].metadata["email"], json!(user.email));

    let token = mail.queued::<ResetPasswordEmail>()[0].mailable().token.clone();
    app.post("/reset-password")
        .form([
            ("token", token.as_str()),
            ("email", user.email.as_str()),
            ("password", "new-password"),
            ("password_confirmation", "new-password"),
        ])
        .await
        .assert_redirect_to("/login");

    let reset = recorded(SecurityEventKind::AuthPasswordReset).await?;
    assert_eq!(reset.len(), 1);
    assert_eq!(reset[0].user_id, Some(user.id));
    assert_eq!(reset[0].subject.as_deref(), Some(user.email.as_str()));

    app.post("/register")
        .form([
            ("name", "Taylor Otwell"),
            ("email", "taylor@example.com"),
            ("password", "password123"),
            ("password_confirmation", "password123"),
        ])
        .await
        .assert_redirect_to("/dashboard");

    let newcomer = User::first_where(User::email.eq("taylor@example.com"))
        .await?
        .expect("registered user exists");
    let registered = recorded(SecurityEventKind::AuthRegistered).await?;
    assert_eq!(registered.len(), 1);
    assert_eq!(registered[0].user_id, Some(newcomer.id));
    assert_eq!(registered[0].subject.as_deref(), Some("taylor@example.com"));
    // Registration logs the user in without going through the login form.
    assert!(recorded(SecurityEventKind::AuthLoginSucceeded).await?.is_empty());

    Ok(())
}

#[laravel::test]
async fn password_reset_requests_for_unknown_emails_are_recorded(app: Application) -> laravel::Result<()> {
    app.post("/forgot-password")
        .form([("email", "nobody@example.com")])
        .await
        .assert_redirect();

    let requested = SecurityEvent::query()
        .filter(SecurityEvent::event.eq(SecurityEventKind::AuthPasswordResetRequested.as_str()))
        .get()
        .await?;
    assert_eq!(requested.len(), 1);
    assert_eq!(requested[0].user_id, None);
    assert_eq!(requested[0].subject.as_deref(), Some("nobody@example.com"));

    Ok(())
}

#[laravel::test]
async fn inviting_or_importing_users_records_no_password_reset_request(app: Application) -> laravel::Result<()> {
    let mail = mail::fake();
    let admin = User::factory().admin().create().await?;

    app.post("/users")
        .acting_as(&admin)
        .json(json!({ "name": "New Member", "email": "new@example.com", "verified": true }))
        .await
        .assert_redirect_to("/users");

    app.post("/users/import")
        .acting_as(&admin)
        .attach(
            "file",
            Attachment::from_data(
                b"name,email,verified\nAlice,alice@example.com,true\n".to_vec(),
                "users.csv",
            ),
        )
        .await
        .assert_redirect();

    // Both invitations went out, so the absence below is not a skipped send.
    mail.assert_queued_times::<ResetPasswordEmail>(2);
    assert!(
        !SecurityEvent::query()
            .filter(SecurityEvent::event.eq(SecurityEventKind::AuthPasswordResetRequested.as_str()))
            .exists()
            .await?
    );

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
        .filter(SecurityEvent::event.eq(SecurityEventKind::AuthzDenied.as_str()))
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

    let created_event = SecurityEvent::first_where(SecurityEvent::event.eq(SecurityEventKind::UserCreated.as_str()))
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
        .filter(SecurityEvent::event.eq(SecurityEventKind::RolePermissionsChanged.as_str()))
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

    let role_event = SecurityEvent::first_where(SecurityEvent::event.eq(SecurityEventKind::RoleAssigned.as_str()))
        .await?
        .expect("role.assigned event recorded");
    assert_eq!(role_event.user_id, Some(admin.id));
    assert_eq!(role_event.target_user_id, Some(target.id));
    assert_eq!(role_event.metadata["roles"], json!(["editor"]));

    app.delete(format!("/users/{}", target.id))
        .acting_as(&admin)
        .await
        .assert_redirect();

    let deleted_event = SecurityEvent::first_where(SecurityEvent::event.eq(SecurityEventKind::UserDeleted.as_str()))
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

    SecurityEvent::record(SecurityEventKind::AuthLoginFailed)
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
        .await;

    queue.assert_pushed_where::<RecordSecurityEvent>(|job| {
        job.event == SecurityEventKind::AuthLoginFailed.as_str()
            && job.metadata.get("email") == Some(&json!("user@example.com"))
            && job.metadata.get("password").is_none()
            && job.metadata.get("body").is_none()
            && job.metadata["nested"].get("api_token").is_none()
            && job.metadata["nested"].get("safe_field") == Some(&json!("kept"))
    });

    drop(queue);

    // Direct job execution also strips sensitive keys as defense-in-depth.
    app.job(RecordSecurityEvent {
        event: SecurityEventKind::AuthzDenied.as_str().to_owned(),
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

    let stored = SecurityEvent::first_where(SecurityEvent::event.eq(SecurityEventKind::AuthzDenied.as_str()))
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
            event: SecurityEventKind::AuthLoginFailed.as_str(),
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
        event: SecurityEventKind::AuthLoginSucceeded.as_str(),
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
        event: SecurityEventKind::UserDeleted.as_str().to_owned(),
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

    let stored = SecurityEvent::first_where(SecurityEvent::event.eq(SecurityEventKind::UserDeleted.as_str()))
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
        (SecurityEventKind::RolePermissionsChanged, Severity::Critical),
        (SecurityEventKind::AuthzDenied, Severity::High),
        (SecurityEventKind::AuthLoginFailed, Severity::Warning),
        (SecurityEventKind::AuthLoginSucceeded, Severity::Info),
    ];

    for (event, expected_severity) in cases {
        SecurityEvent::record(event).dispatch().await;

        let stored = SecurityEvent::first_where(SecurityEvent::event.eq(event.as_str()))
            .await?
            .expect("event persisted");
        assert_eq!(
            stored.severity,
            expected_severity.as_str(),
            "default severity for {event:?}"
        );
    }

    SecurityEvent::record(SecurityEventKind::AuthLoginSucceeded)
        .severity(Severity::Critical.as_str())
        .subject("vip-login")
        .dispatch()
        .await;

    let overridden = SecurityEvent::first_where(SecurityEvent::subject.eq("vip-login"))
        .await?
        .expect("overridden event persisted");
    assert_eq!(overridden.severity, Severity::Critical.as_str());

    Ok(())
}

#[laravel::test]
async fn security_events_page_filters_by_severity_and_computes_24h_summary(app: Application) -> laravel::Result<()> {
    let admin = User::factory().admin().create().await?;
    let now = laravel::now();

    create!(SecurityEvent::factory() {
        event: SecurityEventKind::RolePermissionsChanged.as_str(),
        severity: Severity::Critical.as_str(),
        created_at: now.minus(1.hours()).timestamp(),
    })
    .await?;
    create!(SecurityEvent::factory() {
        event: SecurityEventKind::AuthzDenied.as_str(),
        severity: Severity::High.as_str(),
        created_at: now.minus(2.hours()).timestamp(),
    })
    .await?;
    create!(SecurityEvent::factory() {
        event: SecurityEventKind::AuthLoginFailed.as_str(),
        severity: Severity::Warning.as_str(),
        created_at: now.minus(3.hours()).timestamp(),
    })
    .await?;
    create!(SecurityEvent::factory() {
        event: SecurityEventKind::AuthLoginSucceeded.as_str(),
        severity: Severity::Info.as_str(),
        created_at: now.minus(4.hours()).timestamp(),
    })
    .await?;
    // Older than 24h: included in table total, excluded from 24h summary cards.
    create!(SecurityEvent::factory() {
        event: SecurityEventKind::AuthzDenied.as_str(),
        severity: Severity::High.as_str(),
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

    app.get(format!("/security?severity={}", Severity::High.as_str()))
        .acting_as(&admin)
        .await
        .assert_ok()
        .assert_inertia()
        .equals("events.total", 2)
        .equals("events.data.0.severity", Severity::High.as_str());

    Ok(())
}

#[laravel::test]
async fn admin_can_update_and_reset_severity_rules_with_audit_trail(app: Application) -> laravel::Result<()> {
    let admin = User::factory().admin().create().await?;

    app.put("/security/severities")
        .acting_as(&admin)
        .json(json!({
            "rules": [
                { "event": SecurityEventKind::AuthLoginFailed.as_str(), "severity": Severity::Critical.as_str() },
                { "event": SecurityEventKind::AuthLoginSucceeded.as_str(), "severity": Severity::Warning.as_str() },
            ]
        }))
        .await
        .assert_redirect_to("/security");

    let audit =
        SecurityEvent::first_where(SecurityEvent::event.eq(SecurityEventKind::SecuritySeverityChanged.as_str()))
            .await?
            .expect("severity change audit event recorded");
    assert_eq!(audit.user_id, Some(admin.id));
    assert_eq!(audit.severity, Severity::High.as_str());
    assert_eq!(audit.metadata["changes"].as_array().map(Vec::len), Some(2));

    // Subsequent events automatically use the configured override.
    SecurityEvent::record(SecurityEventKind::AuthLoginFailed)
        .subject("after-rule-update")
        .dispatch()
        .await;

    let updated = SecurityEvent::first_where(SecurityEvent::subject.eq("after-rule-update"))
        .await?
        .expect("event after rule update persisted");
    assert_eq!(updated.severity, Severity::Critical.as_str());

    app.delete("/security/severities")
        .acting_as(&admin)
        .await
        .assert_redirect_to("/security");

    SecurityEvent::record(SecurityEventKind::AuthLoginFailed)
        .subject("after-rule-reset")
        .dispatch()
        .await;

    let reset_event = SecurityEvent::first_where(SecurityEvent::subject.eq("after-rule-reset"))
        .await?
        .expect("event after rule reset persisted");
    assert_eq!(reset_event.severity, Severity::Warning.as_str());

    let reset_audits = SecurityEvent::query()
        .filter(SecurityEvent::event.eq(SecurityEventKind::SecuritySeverityChanged.as_str()))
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
                { "event": SecurityEventKind::AuthLoginFailed.as_str(), "severity": "catastrophic" }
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
                { "event": SecurityEventKind::AuthLoginFailed.as_str(), "severity": "critical" }
            ]
        }))
        .await
        .assert_forbidden();

    app.delete("/security/severities")
        .acting_as(&auditor)
        .await
        .assert_forbidden();

    let denials = SecurityEvent::query()
        .filter(SecurityEvent::event.eq(SecurityEventKind::AuthzDenied.as_str()))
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

    for severity in Severity::ALL.iter().map(|severity| severity.as_str()) {
        let has_level = SecurityEvent::query()
            .filter(SecurityEvent::severity.eq(severity))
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

#[laravel::test]
async fn security_event_kinds_round_trip_and_keep_their_stored_names(_app: Application) -> laravel::Result<()> {
    let names = [
        (SecurityEventKind::AuthLoginSucceeded, "auth.login_success"),
        (SecurityEventKind::AuthLoginFailed, "auth.login_failed"),
        (SecurityEventKind::AuthRateLimited, "auth.rate_limited"),
        (SecurityEventKind::AuthRegistered, "auth.registered"),
        (
            SecurityEventKind::AuthPasswordResetRequested,
            "auth.password_reset_requested",
        ),
        (SecurityEventKind::AuthPasswordReset, "auth.password_reset"),
        (SecurityEventKind::AuthzDenied, "authz.denied"),
        (SecurityEventKind::RoleAssigned, "role.assigned"),
        (SecurityEventKind::RolePermissionsChanged, "role.permissions_changed"),
        (SecurityEventKind::UserCreated, "user.created"),
        (SecurityEventKind::UserDeleted, "user.deleted"),
        (SecurityEventKind::ImpersonationStarted, "impersonation.started"),
        (SecurityEventKind::ImpersonationStopped, "impersonation.stopped"),
        (SecurityEventKind::ExportRequested, "export.requested"),
        (SecurityEventKind::ExportCompleted, "export.completed"),
        (SecurityEventKind::ExportDenied, "export.denied"),
        (SecurityEventKind::ImportCompleted, "import.completed"),
        (SecurityEventKind::SecuritySeverityChanged, "security.severity_changed"),
    ];
    assert_eq!(SecurityEventKind::ALL.len(), 18);
    assert_eq!(names.len(), SecurityEventKind::ALL.len());
    for (kind, name) in names {
        assert_eq!(kind.as_str(), name);
        assert!(SecurityEventKind::ALL.contains(&kind), "{kind:?} missing from ALL");
    }

    for &kind in SecurityEventKind::ALL {
        assert_eq!(SecurityEventKind::parse(kind.as_str()), Some(kind));
        assert_eq!(
            kind.spike_monitored(),
            [
                SecurityEventKind::AuthLoginFailed,
                SecurityEventKind::AuthRateLimited,
                SecurityEventKind::AuthzDenied,
            ]
            .contains(&kind),
            "spike monitoring for {kind:?}"
        );
        assert_eq!(
            kind.capped(),
            [SecurityEventKind::AuthRateLimited, SecurityEventKind::AuthzDenied].contains(&kind),
            "flood cap for {kind:?}"
        );
    }

    assert_eq!(SecurityEventKind::AuthRegistered.default_severity(), Severity::Info);
    assert_eq!(
        SecurityEventKind::AuthPasswordResetRequested.default_severity(),
        Severity::Info
    );
    assert_eq!(
        SecurityEventKind::AuthPasswordReset.default_severity(),
        Severity::Warning
    );
    assert_eq!(
        SecurityEventKind::RolePermissionsChanged.default_severity(),
        Severity::Critical
    );
    assert_eq!(Severity::parse("bogus"), None);

    Ok(())
}

#[laravel::test]
async fn recorded_events_take_ip_and_user_agent_from_the_request_context(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.post("/login")
        .with_ip([203, 0, 113, 9])
        .header("user-agent", "probe/1.0")
        .form([("email", user.email.as_str()), ("password", "wrong-pass-attempt")])
        .await
        .assert_invalid(&["email"]);

    let failed = SecurityEvent::first_where(SecurityEvent::event.eq(SecurityEventKind::AuthLoginFailed.as_str()))
        .await?
        .expect("auth.login_failed event recorded");
    assert_eq!(failed.ip.as_deref(), Some("203.0.113.9"));
    assert_eq!(failed.user_agent.as_deref(), Some("probe/1.0"));

    Ok(())
}

#[laravel::test]
async fn long_user_agents_are_truncated(app: Application) -> laravel::Result<()> {
    app.post("/login")
        .header("user-agent", "a".repeat(600))
        .form([("email", "nobody@example.com"), ("password", "wrong-pass-attempt")])
        .await
        .assert_invalid(&["email"]);

    let failed = SecurityEvent::first_where(SecurityEvent::event.eq(SecurityEventKind::AuthLoginFailed.as_str()))
        .await?
        .expect("auth.login_failed event recorded");
    assert_eq!(failed.user_agent, Some("a".repeat(512)));

    Ok(())
}

#[laravel::test]
async fn events_recorded_outside_a_request_have_no_ip(_app: Application) -> laravel::Result<()> {
    SecurityEvent::record(SecurityEventKind::ImportCompleted)
        .subject("x")
        .dispatch()
        .await;

    let event = SecurityEvent::first_where(SecurityEvent::subject.eq("x"))
        .await?
        .expect("event recorded");
    assert_eq!(event.ip, None);
    assert_eq!(event.user_agent, None);

    Ok(())
}

// The testing environment sends every job to the default connection, so the whole
// queue has to be broken: a database queue pointing at a table that does not exist.
fn app_with_broken_queue() -> Application {
    app::testing::configure()
        .with_envs([("QUEUE_CONNECTION", "database"), ("DB_QUEUE_TABLE", "missing_jobs")])
        .create()
}

#[laravel::test(app = app_with_broken_queue)]
async fn a_failing_recorder_never_fails_the_request(app: Application) -> laravel::Result<()> {
    let user = create!(User::factory() { password: "super-secret-password" }).await?;

    app.post("/login")
        .form([("email", user.email.as_str()), ("password", "super-secret-password")])
        .await
        .assert_redirect_to("/dashboard");

    Ok(())
}

fn app_with_low_spike_threshold() -> Application {
    app::testing::configure()
        .with_env("SECURITY_SPIKE_THRESHOLD", "3")
        .create()
}

#[laravel::test(app = app_with_low_spike_threshold)]
async fn capped_events_stop_at_the_spike_threshold_per_window_but_still_alert(app: Application) -> laravel::Result<()> {
    let mail = mail::fake();
    let admin = User::factory().admin().create().await?;
    let user = User::factory().create().await?;
    let denials = || SecurityEvent::query().filter(SecurityEvent::event.eq(SecurityEventKind::AuthzDenied.as_str()));

    for _ in 0..10 {
        app.get("/security").acting_as(&user).await.assert_forbidden();
    }

    assert_eq!(denials().count().await?, 3);
    assert_eq!(app::console::detect_security_spikes().await?, 1);
    mail.assert_queued_to::<SecuritySpikeAlert>(&admin.email);
    mail.assert_queued_times::<SecuritySpikeAlert>(1);

    app.get("/security")
        .with_ip([203, 0, 113, 9])
        .acting_as(&user)
        .await
        .assert_forbidden();
    app.get("/roles").acting_as(&user).await.assert_forbidden();
    assert_eq!(denials().count().await?, 5);

    app.travel(16.minutes());
    app.get("/security").acting_as(&user).await.assert_forbidden();
    assert_eq!(denials().count().await?, 6);

    Ok(())
}

#[laravel::test]
async fn changed_severity_rules_apply_to_the_next_event(app: Application) -> laravel::Result<()> {
    let admin = User::factory().admin().create().await?;

    SecurityEvent::record(SecurityEventKind::ExportRequested)
        .subject("before-rule-change")
        .dispatch()
        .await;

    app.put("/security/severities")
        .acting_as(&admin)
        .json(json!({
            "rules": [
                { "event": SecurityEventKind::ExportRequested.as_str(), "severity": Severity::High.as_str() },
            ]
        }))
        .await
        .assert_redirect_to("/security");

    SecurityEvent::record(SecurityEventKind::ExportRequested)
        .subject("after-rule-change")
        .dispatch()
        .await;

    let rows = SecurityEvent::query()
        .filter(SecurityEvent::event.eq(SecurityEventKind::ExportRequested.as_str()))
        .order_by(SecurityEvent::id.asc())
        .get()
        .await?;
    assert_eq!(rows[0].severity, Severity::Info.as_str());
    assert_eq!(rows[1].severity, Severity::High.as_str());

    Ok(())
}

#[laravel::test]
async fn resetting_severity_rules_applies_to_the_next_event(app: Application) -> laravel::Result<()> {
    let admin = User::factory().admin().create().await?;

    app.put("/security/severities")
        .acting_as(&admin)
        .json(json!({
            "rules": [
                { "event": SecurityEventKind::ExportRequested.as_str(), "severity": Severity::High.as_str() },
            ]
        }))
        .await
        .assert_redirect_to("/security");

    SecurityEvent::record(SecurityEventKind::ExportRequested)
        .subject("before-reset")
        .dispatch()
        .await;

    app.delete("/security/severities")
        .acting_as(&admin)
        .await
        .assert_redirect_to("/security");

    SecurityEvent::record(SecurityEventKind::ExportRequested)
        .subject("after-reset")
        .dispatch()
        .await;

    let rows = SecurityEvent::query()
        .filter(SecurityEvent::event.eq(SecurityEventKind::ExportRequested.as_str()))
        .order_by(SecurityEvent::id.asc())
        .get()
        .await?;
    assert_eq!(rows[0].severity, Severity::High.as_str());
    assert_eq!(rows[1].severity, Severity::Info.as_str());

    Ok(())
}

fn app_with_broken_cache() -> Application {
    app::testing::configure()
        .with_envs([("CACHE_STORE", "database"), ("DB_CACHE_TABLE", "missing_cache")])
        .create()
}

#[laravel::test(app = app_with_broken_cache)]
async fn a_failing_cache_never_loses_severity_change_audits(app: Application) -> laravel::Result<()> {
    let admin = User::factory().admin().create().await?;

    app.put("/security/severities")
        .acting_as(&admin)
        .json(json!({
            "rules": [
                { "event": SecurityEventKind::SecuritySeverityChanged.as_str(), "severity": Severity::Critical.as_str() },
            ]
        }))
        .await
        .assert_redirect_to("/security");

    app.delete("/security/severities")
        .acting_as(&admin)
        .await
        .assert_redirect_to("/security");

    let audits = SecurityEvent::query()
        .filter(SecurityEvent::event.eq(SecurityEventKind::SecuritySeverityChanged.as_str()))
        .order_by(SecurityEvent::id.asc())
        .get()
        .await?;
    assert_eq!(audits.len(), 2);
    assert_eq!(audits[0].severity, Severity::Critical.as_str());
    assert_eq!(audits[1].severity, Severity::High.as_str());

    Ok(())
}
