use std::net::Ipv6Addr;

use app::jobs::RecordSecurityEvent;
use app::mail::{EmailChangedNotice, PasswordChangedNotice, SecuritySpikeAlert};
use app::models::{Permission, Role, SecurityEvent, SecurityEventKind, SecurityEventSeverity, Severity, User};
use app::seeders;
use laravel::auth::ResetPasswordEmail;
use laravel::http::client::Attachment;
use laravel::model::create;
use laravel::queue::Queueable;
use laravel::testing::prelude::*;
use laravel::{context, mail, queue};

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
        context: None,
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
        context: None,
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
        .severity(Severity::Critical)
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
async fn security_events_summary_counts_attacks_in_the_last_24_hours(app: Application) -> laravel::Result<()> {
    let admin = User::factory().admin().create().await?;
    let now = laravel::now();

    for (kind, hours_ago) in [
        (SecurityEventKind::AttackProbe, 1),
        (SecurityEventKind::AttackSqli, 2),
        (SecurityEventKind::AuthzDenied, 3),
        (SecurityEventKind::AttackScan, 48),
    ] {
        create!(SecurityEvent::factory() {
            event: kind.as_str(),
            created_at: now.minus(hours_ago.hours()).timestamp(),
        })
        .await?;
    }

    app.get("/security")
        .acting_as(&admin)
        .await
        .assert_ok()
        .assert_inertia()
        .equals("summary.attacks_24h", 2);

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
async fn database_seeder_includes_every_attack_kind(app: Application) -> laravel::Result<()> {
    app.seed(seeders::database).await;

    for kind in SecurityEventKind::ALL
        .iter()
        .filter(|kind| kind.as_str().starts_with("attack."))
    {
        assert!(
            !events_of(*kind).await?.is_empty(),
            "expected a seeded {} event",
            kind.as_str()
        );
    }

    Ok(())
}

#[laravel::test]
async fn seeded_demo_events_carry_request_context(app: Application) -> laravel::Result<()> {
    app.seed(seeders::database).await;

    let admin = User::first_where(User::email.eq("admin@example.com"))
        .await?
        .expect("demo admin");
    let events = SecurityEvent::query().get().await?;

    for event in &events {
        let context = event.context.as_ref().expect("every demo event has a request context");
        let request_id = context["request_id"].as_str().expect("request id");
        assert_eq!(request_id.len(), 32);
        assert!(request_id.chars().all(|c| c.is_ascii_hexdigit()));
        assert!(context["method"].is_string());

        // Signature matches are recorded before routing.
        let unrouted = [
            SecurityEventKind::AttackProbe,
            SecurityEventKind::AttackSqli,
            SecurityEventKind::AttackXss,
            SecurityEventKind::AttackPathTraversal,
            SecurityEventKind::AttackCommandInjection,
            SecurityEventKind::AttackTemplateInjection,
            SecurityEventKind::AttackScanner,
        ]
        .iter()
        .any(|kind| event.event == kind.as_str());
        if event.event == SecurityEventKind::AttackScan.as_str() {
            assert_eq!(context["route"], "/{fallback}");
        } else if unrouted {
            assert!(context.get("route").is_none());
        } else {
            assert!(context["route"].as_str().is_some_and(|route| route.starts_with('/')));
        }
    }

    let impersonated: Vec<&SecurityEvent> = events
        .iter()
        .filter(|event| {
            event
                .context
                .as_ref()
                .is_some_and(|context| context.get("impersonator").is_some())
        })
        .collect();
    assert!(
        !impersonated.is_empty(),
        "demo data shows an action taken during impersonation"
    );
    for event in &impersonated {
        let context = event.context.as_ref().expect("context");
        assert_eq!(context["impersonator"]["id"], admin.id);
        assert_eq!(context["impersonator"]["email"], admin.email.as_str());
    }

    let started = events
        .iter()
        .find(|event| event.event == SecurityEventKind::ImpersonationStarted.as_str())
        .expect("impersonation.started demo event");
    assert!(
        started
            .context
            .as_ref()
            .is_some_and(|context| context.get("impersonator").is_none())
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
        (SecurityEventKind::AuthPasswordChanged, "auth.password_changed"),
        (SecurityEventKind::UserUpdated, "user.updated"),
        (SecurityEventKind::UserEmailChanged, "user.email_changed"),
        (SecurityEventKind::UserAccountDeleted, "user.account_deleted"),
        (SecurityEventKind::RoleDeleted, "role.deleted"),
        (SecurityEventKind::PermissionCreated, "permission.created"),
        (SecurityEventKind::RequestThrottled, "request.throttled"),
        (SecurityEventKind::AttackProbe, "attack.probe"),
        (SecurityEventKind::AttackScan, "attack.scan"),
        (SecurityEventKind::AttackSqli, "attack.sqli"),
        (SecurityEventKind::AttackXss, "attack.xss"),
        (SecurityEventKind::AttackPathTraversal, "attack.path_traversal"),
        (SecurityEventKind::AttackCommandInjection, "attack.command_injection"),
        (SecurityEventKind::AttackTemplateInjection, "attack.template_injection"),
        (SecurityEventKind::AttackScanner, "attack.scanner"),
        (
            SecurityEventKind::AttackCredentialStuffing,
            "attack.credential_stuffing",
        ),
        (SecurityEventKind::AttackMaliciousUpload, "attack.malicious_upload"),
    ];
    assert_eq!(SecurityEventKind::ALL.len(), 35);
    assert_eq!(names.len(), SecurityEventKind::ALL.len());
    for (kind, name) in names {
        assert_eq!(kind.as_str(), name);
        assert!(SecurityEventKind::ALL.contains(&kind), "{kind:?} missing from ALL");
    }

    for &kind in SecurityEventKind::ALL {
        assert_eq!(SecurityEventKind::parse(kind.as_str()), Some(kind));
        assert_eq!(kind.is_attack(), kind.as_str().starts_with("attack."), "{kind:?}");
        assert_eq!(
            kind.spike_monitored(),
            [
                SecurityEventKind::AuthLoginFailed,
                SecurityEventKind::AuthRateLimited,
                SecurityEventKind::AuthzDenied,
                SecurityEventKind::RequestThrottled,
            ]
            .contains(&kind)
                || (kind.is_attack()
                    && ![
                        SecurityEventKind::AttackProbe,
                        SecurityEventKind::AttackScan,
                        SecurityEventKind::AttackScanner,
                    ]
                    .contains(&kind)),
            "spike monitoring for {kind:?}"
        );
        assert_eq!(
            kind.capped(),
            [
                SecurityEventKind::AuthRateLimited,
                SecurityEventKind::AuthzDenied,
                SecurityEventKind::RequestThrottled,
            ]
            .contains(&kind)
                || kind.is_attack(),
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
    for (kind, severity) in [
        (SecurityEventKind::AuthPasswordChanged, Severity::Warning),
        (SecurityEventKind::UserUpdated, Severity::Info),
        (SecurityEventKind::UserEmailChanged, Severity::Warning),
        (SecurityEventKind::UserAccountDeleted, Severity::Warning),
        (SecurityEventKind::RoleDeleted, Severity::High),
        (SecurityEventKind::PermissionCreated, Severity::Warning),
        (SecurityEventKind::RequestThrottled, Severity::Warning),
        (SecurityEventKind::AttackProbe, Severity::High),
        (SecurityEventKind::AttackScan, Severity::Warning),
        (SecurityEventKind::AttackSqli, Severity::High),
        (SecurityEventKind::AttackXss, Severity::Warning),
        (SecurityEventKind::AttackPathTraversal, Severity::High),
        (SecurityEventKind::AttackCommandInjection, Severity::High),
        (SecurityEventKind::AttackTemplateInjection, Severity::High),
        (SecurityEventKind::AttackScanner, Severity::Warning),
        (SecurityEventKind::AttackCredentialStuffing, Severity::High),
        (SecurityEventKind::AttackMaliciousUpload, Severity::High),
    ] {
        assert_eq!(kind.default_severity(), severity, "default severity for {kind:?}");
    }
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

#[laravel::test(app = app_with_low_spike_threshold)]
async fn one_stuffing_or_upload_attack_alerts_but_background_noise_never_does(
    _app: Application,
) -> laravel::Result<()> {
    let mail = mail::fake();
    let admin = User::factory().admin().create().await?;

    for kind in [
        SecurityEventKind::AttackProbe,
        SecurityEventKind::AttackScan,
        SecurityEventKind::AttackScanner,
    ] {
        for _ in 0..3 {
            SecurityEvent::record(kind).dispatch().await;
        }
    }
    SecurityEvent::record(SecurityEventKind::AttackSqli).dispatch().await;
    assert_eq!(app::console::detect_security_spikes().await?, 0);

    SecurityEvent::record(SecurityEventKind::AttackCredentialStuffing)
        .dispatch()
        .await;
    assert_eq!(app::console::detect_security_spikes().await?, 1);
    SecurityEvent::record(SecurityEventKind::AttackMaliciousUpload)
        .dispatch()
        .await;
    assert_eq!(app::console::detect_security_spikes().await?, 1);
    mail.assert_queued_to::<SecuritySpikeAlert>(&admin.email);
    mail.assert_queued_times::<SecuritySpikeAlert>(2);

    Ok(())
}

#[laravel::test(app = app_with_low_spike_threshold)]
async fn attack_kinds_are_capped_per_network_regardless_of_subject(_app: Application) -> laravel::Result<()> {
    let probes = || SecurityEvent::query().filter(SecurityEvent::event.eq(SecurityEventKind::AttackProbe.as_str()));

    for (network, expected) in [("203.0.113.9", 3), ("198.51.100.7", 6)] {
        context::add_hidden(SecurityEvent::IP_NETWORK_CONTEXT_KEY, network);

        for i in 0..30 {
            SecurityEvent::record(SecurityEventKind::AttackProbe)
                .subject(format!("/p{i}"))
                .dispatch()
                .await;
        }

        assert_eq!(probes().count().await?, expected);
    }

    Ok(())
}

#[laravel::test(app = app_with_low_spike_threshold)]
async fn capped_events_share_a_bucket_across_an_ipv6_client_network(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let denials = || SecurityEvent::query().filter(SecurityEvent::event.eq(SecurityEventKind::AuthzDenied.as_str()));

    for host in 1..=10 {
        app.get("/security")
            .with_ip(Ipv6Addr::new(0x2001, 0xdb8, 0, 0, 0, 0, 0, host))
            .acting_as(&user)
            .await
            .assert_forbidden();
    }

    assert_eq!(denials().count().await?, 3);
    assert_eq!(denials().filter(SecurityEvent::ip.eq("2001:db8::1")).count().await?, 1);

    app.get("/security")
        .with_ip(Ipv6Addr::new(0x2001, 0xdb8, 0, 1, 0, 0, 0, 1))
        .acting_as(&user)
        .await
        .assert_forbidden();
    assert_eq!(denials().count().await?, 4);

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

#[laravel::test]
async fn severity_changes_are_diffed_against_the_table_not_a_stale_cache(app: Application) -> laravel::Result<()> {
    let admin = User::factory().admin().create().await?;

    SecurityEvent::effective_severities().await?;
    create!(SecurityEventSeverity {
        event: SecurityEventKind::ExportRequested.as_str(),
        severity: Severity::High.as_str(),
    })
    .await?;

    app.put("/security/severities")
        .acting_as(&admin)
        .json(json!({
            "rules": [
                { "event": SecurityEventKind::ExportRequested.as_str(), "severity": Severity::Info.as_str() },
            ]
        }))
        .await
        .assert_redirect_to("/security");

    let audit =
        SecurityEvent::first_where(SecurityEvent::event.eq(SecurityEventKind::SecuritySeverityChanged.as_str()))
            .await?
            .expect("severity change audit event recorded");
    assert_eq!(audit.metadata["changes"][0]["from"], Severity::High.as_str());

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

async fn events_of(kind: SecurityEventKind) -> laravel::Result<Vec<SecurityEvent>> {
    Ok(SecurityEvent::query()
        .filter(SecurityEvent::event.eq(kind.as_str()))
        .order_by(SecurityEvent::id.asc())
        .get()
        .await?
        .into_iter()
        .collect())
}

#[laravel::test]
async fn changing_password_is_recorded(app: Application) -> laravel::Result<()> {
    let user = create!(User::factory() { password: "old-password" }).await?;

    app.put("/settings/password")
        .acting_as(&user)
        .form([
            ("current_password", "old-password"),
            ("password", "new-password"),
            ("password_confirmation", "new-password"),
        ])
        .await
        .assert_redirect();

    let changed = events_of(SecurityEventKind::AuthPasswordChanged).await?;
    assert_eq!(changed.len(), 1);
    assert_eq!(changed[0].user_id, Some(user.id));
    assert_eq!(changed[0].subject.as_deref(), Some(user.email.as_str()));
    assert!(!changed[0].metadata.to_string().contains("new-password"));

    Ok(())
}

#[laravel::test]
async fn admin_editing_a_user_records_changed_field_names_only(app: Application) -> laravel::Result<()> {
    let admin = User::factory().admin().create().await?;
    let target = create!(User::factory() { name: "Old Name" }).await?;
    let form = json!({ "name": "Fresh Name", "email": target.email });

    for _ in 0..2 {
        app.patch(format!("/users/{}", target.id))
            .acting_as(&admin)
            .json(form.clone())
            .await
            .assert_redirect_to("/users");
    }

    let updated = events_of(SecurityEventKind::UserUpdated).await?;
    assert_eq!(updated.len(), 1, "an unchanged resubmission records nothing");
    assert_eq!(updated[0].user_id, Some(admin.id));
    assert_eq!(updated[0].target_user_id, Some(target.id));
    assert_eq!(updated[0].metadata["changed"], json!(["name"]));
    let metadata = updated[0].metadata.to_string();
    assert!(!metadata.contains("Old Name") && !metadata.contains("Fresh Name"));
    assert!(events_of(SecurityEventKind::UserEmailChanged).await?.is_empty());

    Ok(())
}

#[laravel::test]
async fn email_changes_record_old_and_new_addresses(app: Application) -> laravel::Result<()> {
    let _mail = mail::fake();
    let admin = User::factory().admin().create().await?;
    let user = User::factory().create().await?;

    app.patch("/settings/profile")
        .acting_as(&user)
        .form([("name", user.name.as_str()), ("email", "self@example.com")])
        .await
        .assert_redirect();
    app.patch(format!("/users/{}", user.id))
        .acting_as(&admin)
        .json(json!({ "name": user.name, "email": "admin-set@example.com" }))
        .await
        .assert_redirect_to("/users");

    let changes = events_of(SecurityEventKind::UserEmailChanged).await?;
    assert_eq!(changes.len(), 2);
    assert_eq!(changes[0].user_id, Some(user.id));
    assert_eq!(changes[0].target_user_id, Some(user.id));
    assert_eq!(changes[0].metadata["old_email"], json!(user.email));
    assert_eq!(changes[0].metadata["new_email"], json!("self@example.com"));
    assert_eq!(changes[1].user_id, Some(admin.id));
    assert_eq!(changes[1].target_user_id, Some(user.id));
    assert_eq!(changes[1].metadata["old_email"], json!("self@example.com"));
    assert_eq!(changes[1].metadata["new_email"], json!("admin-set@example.com"));

    let updated = events_of(SecurityEventKind::UserUpdated).await?;
    assert_eq!(updated.len(), 1);
    assert_eq!(updated[0].metadata["changed"], json!(["email"]));

    Ok(())
}

#[laravel::test]
async fn self_deleting_an_account_is_recorded_with_the_original_id(app: Application) -> laravel::Result<()> {
    let user = create!(User::factory() { password: "secret-password" }).await?;

    app.delete("/settings/profile")
        .acting_as(&user)
        .form([("password", "secret-password")])
        .await
        .assert_redirect_to("/");

    let deleted = events_of(SecurityEventKind::UserAccountDeleted).await?;
    assert_eq!(deleted.len(), 1);
    assert_eq!(deleted[0].user_id, None);
    assert_eq!(deleted[0].metadata["original_user_id"], json!(user.id));
    assert_eq!(deleted[0].subject.as_deref(), Some(user.email.as_str()));

    Ok(())
}

#[laravel::test]
async fn deleting_a_role_and_creating_a_permission_are_recorded(app: Application) -> laravel::Result<()> {
    let admin = User::factory().admin().create().await?;

    app.post("/permissions")
        .acting_as(&admin)
        .json(json!({ "name": "posts.publish" }))
        .await
        .assert_redirect();

    let permission = Permission::first_where(Permission::name.eq("posts.publish"))
        .await?
        .expect("permission exists");
    let role = create!(Role { name: "editor" }).await?;
    role.permissions().attach(&permission).await?;

    app.delete(format!("/roles/{}", role.id))
        .acting_as(&admin)
        .await
        .assert_redirect();

    let created = events_of(SecurityEventKind::PermissionCreated).await?;
    assert_eq!(created.len(), 1);
    assert_eq!(created[0].user_id, Some(admin.id));
    assert_eq!(created[0].subject.as_deref(), Some("posts.publish"));
    assert_eq!(created[0].metadata["permission_id"], json!(permission.id));

    let deleted = events_of(SecurityEventKind::RoleDeleted).await?;
    assert_eq!(deleted.len(), 1);
    assert_eq!(deleted[0].user_id, Some(admin.id));
    assert_eq!(deleted[0].subject.as_deref(), Some("editor"));
    assert_eq!(deleted[0].metadata["role_id"], json!(role.id));
    assert_eq!(deleted[0].metadata["permissions"], json!(["posts.publish"]));

    Ok(())
}

#[laravel::test]
async fn throttled_requests_are_recorded(app: Application) -> laravel::Result<()> {
    let admin = User::factory().admin().create().await?;

    for _ in 0..6 {
        app.post("/forgot-password")
            .form([("email", "nobody@example.com")])
            .await
            .assert_redirect();
    }
    app.post("/forgot-password")
        .form([("email", "nobody@example.com")])
        .await
        .assert_status(429);

    let throttled = events_of(SecurityEventKind::RequestThrottled).await?;
    assert_eq!(throttled.len(), 1);
    assert_eq!(throttled[0].subject.as_deref(), Some("POST /forgot-password"));
    assert_eq!(throttled[0].metadata["method"], json!("POST"));
    assert_eq!(throttled[0].metadata["path"], json!("/forgot-password"));

    app.get("/security")
        .acting_as(&admin)
        .await
        .assert_ok()
        .assert_inertia()
        .equals("summary.denied_24h", 1);

    Ok(())
}

#[laravel::test]
async fn changing_password_emails_the_account_owner(app: Application) -> laravel::Result<()> {
    let mail = mail::fake();
    let user = create!(User::factory() { password: "old-password" }).await?;

    app.put("/settings/password")
        .acting_as(&user)
        .form([
            ("current_password", "old-password"),
            ("password", "new-password"),
            ("password_confirmation", "new-password"),
        ])
        .await
        .assert_redirect();

    mail.assert_queued_times::<PasswordChangedNotice>(1);
    mail.assert_queued_where::<PasswordChangedNotice>(|queued| {
        queued.has_to(&user.email)
            && queued.mailable().name == user.name
            && queued.html().is_some_and(|html| !html.contains("new-password"))
    });

    Ok(())
}

#[laravel::test]
async fn changing_email_notifies_the_old_address(app: Application) -> laravel::Result<()> {
    let mail = mail::fake();
    let admin = User::factory().admin().create().await?;
    let user = User::factory().create().await?;

    app.patch("/settings/profile")
        .acting_as(&user)
        .form([("name", user.name.as_str()), ("email", "self@example.com")])
        .await
        .assert_redirect();

    mail.assert_queued_times::<EmailChangedNotice>(1);
    mail.assert_queued_where::<EmailChangedNotice>(|queued| {
        queued.has_to(&user.email)
            && !queued.has_to("self@example.com")
            && queued.mailable().new_email == "self@example.com"
    });

    app.patch(format!("/users/{}", user.id))
        .acting_as(&admin)
        .json(json!({ "name": user.name, "email": "admin-set@example.com" }))
        .await
        .assert_redirect_to("/users");

    mail.assert_queued_times::<EmailChangedNotice>(2);
    mail.assert_queued_where::<EmailChangedNotice>(|queued| {
        queued.has_to("self@example.com")
            && !queued.has_to("admin-set@example.com")
            && queued.mailable().new_email == "admin-set@example.com"
    });

    Ok(())
}

#[laravel::test]
async fn pruning_removes_old_events_across_batches(app: Application) -> laravel::Result<()> {
    let expired = laravel::now().minus(91.days()).timestamp();

    SecurityEvent::factory()
        .state(move |event, _| event.created_at(expired))
        .count(2_500)
        .insert()
        .await?;
    SecurityEvent::factory().count(3).insert().await?;

    assert_eq!(SecurityEvent::prune(90).await?, 2_500);
    app.assert_database_count("security_events", 3).await;

    Ok(())
}

#[laravel::test]
async fn events_store_the_request_id_method_and_route_pattern(app: Application) -> laravel::Result<()> {
    let admin = User::factory().admin().create().await?;
    let target = create!(User::factory() { name: "Old Name" }).await?;

    let response = app
        .patch(format!("/users/{}", target.id))
        .acting_as(&admin)
        .json(json!({ "name": "Fresh Name", "email": target.email }))
        .await;
    response.assert_redirect_to("/users");

    let context = events_of(SecurityEventKind::UserUpdated).await?[0]
        .context
        .clone()
        .expect("request context stored");
    assert_eq!(context["request_id"].as_str(), response.header("x-request-id"));
    assert_eq!(context["method"], json!("PATCH"));
    assert_eq!(context["route"], json!("/users/{user}"));

    Ok(())
}

#[laravel::test]
async fn actions_during_impersonation_record_the_impersonator(app: Application) -> laravel::Result<()> {
    let _mail = mail::fake();
    let admin = User::factory().admin().create().await?;
    let member = create!(User::factory() { password: "old-password" }).await?;
    let password_form = [
        ("current_password", "old-password"),
        ("password", "new-password"),
        ("password_confirmation", "new-password"),
    ];

    let started = app
        .post(format!("/users/{}/impersonate", member.id))
        .acting_as(&admin)
        .await;
    started.assert_redirect_to("/dashboard");

    let changed = app
        .put("/settings/password")
        .with_cookies_from(&started)
        .form(password_form)
        .await;
    changed.assert_redirect();

    app.delete("/impersonation")
        .with_cookies_from(&changed)
        .await
        .assert_redirect_to("/users");

    let impersonator = json!({ "id": admin.id, "email": admin.email });
    let context_of = async |kind| -> laravel::Result<serde_json::Value> {
        Ok(events_of(kind).await?[0]
            .context
            .clone()
            .expect("request context stored"))
    };
    assert_eq!(
        context_of(SecurityEventKind::AuthPasswordChanged).await?["impersonator"],
        impersonator
    );
    assert_eq!(
        context_of(SecurityEventKind::ImpersonationStopped).await?["impersonator"],
        impersonator
    );
    assert!(
        context_of(SecurityEventKind::ImpersonationStarted)
            .await?
            .get("impersonator")
            .is_none()
    );

    let other = create!(User::factory() { password: "old-password" }).await?;
    app.put("/settings/password")
        .acting_as(&other)
        .form(password_form)
        .await
        .assert_redirect();

    let direct = events_of(SecurityEventKind::AuthPasswordChanged).await?;
    let direct = direct[1].context.as_ref().expect("request context stored");
    assert!(direct.get("impersonator").is_none());

    Ok(())
}

#[laravel::test]
async fn a_deleted_impersonator_keeps_its_id_in_context(app: Application) -> laravel::Result<()> {
    let admin = User::factory().admin().create().await?;
    let id = admin.id;
    User::query().filter(User::id.eq(id)).delete().await?;

    app.job(RecordSecurityEvent {
        event: SecurityEventKind::UserUpdated.as_str().to_owned(),
        severity: None,
        user_id: None,
        target_user_id: None,
        subject: None,
        ip: None,
        user_agent: None,
        metadata: json!({}),
        context: Some(json!({ "request_id": "x", "method": "POST", "impersonator_id": id })),
        created_at: laravel::now().timestamp(),
    })
    .await
    .assert_succeeded();

    let context = events_of(SecurityEventKind::UserUpdated).await?[0]
        .context
        .clone()
        .expect("context stored");
    assert_eq!(
        context,
        json!({ "request_id": "x", "method": "POST", "impersonator": { "id": id, "email": null } })
    );

    Ok(())
}

#[laravel::test]
async fn events_recorded_outside_a_request_have_no_context(_app: Application) -> laravel::Result<()> {
    SecurityEvent::record(SecurityEventKind::ImportCompleted)
        .subject("x")
        .dispatch()
        .await;

    assert_eq!(events_of(SecurityEventKind::ImportCompleted).await?[0].context, None);

    Ok(())
}

#[laravel::test]
async fn queued_jobs_from_before_the_context_column_still_record(app: Application) -> laravel::Result<()> {
    let payload = json!({
        "event": "import.completed",
        "severity": null,
        "user_id": null,
        "target_user_id": null,
        "subject": "x",
        "ip": null,
        "user_agent": null,
        "metadata": {},
        "created_at": laravel::now().timestamp(),
    });
    // The queue worker's own decoding path.
    let job = <RecordSecurityEvent as Queueable>::__restore(payload).await?;

    app.job(job).await.assert_succeeded();

    let stored = events_of(SecurityEventKind::ImportCompleted).await?;
    assert_eq!(stored.len(), 1);
    assert_eq!(stored[0].context, None);

    Ok(())
}

#[laravel::test]
async fn security_index_rows_include_ids_and_context(app: Application) -> laravel::Result<()> {
    let admin = User::factory().admin().create().await?;
    let target = create!(User::factory() { name: "Old Name" }).await?;

    let response = app
        .patch(format!("/users/{}", target.id))
        .acting_as(&admin)
        .json(json!({ "name": "Fresh Name", "email": target.email }))
        .await;
    response.assert_redirect_to("/users");

    app.get(format!("/security?event={}", SecurityEventKind::UserUpdated.as_str()))
        .acting_as(&admin)
        .await
        .assert_ok()
        .assert_inertia()
        .equals("events.data.0.user_id", admin.id)
        .equals("events.data.0.target_user_id", target.id)
        .equals("events.data.0.context.request_id", response.header("x-request-id"))
        .equals("events.data.0.context.method", "PATCH")
        .equals("events.data.0.context.route", "/users/{user}");

    Ok(())
}

#[laravel::test]
async fn security_search_finds_an_event_by_request_id(app: Application) -> laravel::Result<()> {
    let admin = User::factory().admin().create().await?;
    let target = create!(User::factory() { name: "Old Name" }).await?;
    create!(SecurityEvent::factory() {}).await?;

    let response = app
        .patch(format!("/users/{}", target.id))
        .acting_as(&admin)
        .json(json!({ "name": "Fresh Name", "email": target.email }))
        .await;
    response.assert_redirect_to("/users");
    let request_id = response.header("x-request-id").expect("request id header").to_owned();

    app.get(format!("/security?search={request_id}"))
        .acting_as(&admin)
        .await
        .assert_ok()
        .assert_inertia()
        .equals("events.total", 1)
        .equals("events.data.0.event", SecurityEventKind::UserUpdated.as_str());

    // Only the whole id matches, not a fragment of it.
    app.get(format!("/security?search={}", &request_id[..request_id.len() - 1]))
        .acting_as(&admin)
        .await
        .assert_ok()
        .assert_inertia()
        .equals("events.total", 0);

    Ok(())
}
