use laravel::db::seeder;
use laravel::model::create;
use laravel::time::{Dates, ToSpan};
use serde_json::{Value, json};

use crate::models::{SecurityEvent, SecurityEventKind, User};

const BROWSER: &str =
    "Mozilla/5.0 (X11; Linux x86_64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/130.0 Safari/537.36";
const SCANNER: &str = "python-requests/2.32";

struct Sample<'a> {
    event: SecurityEventKind,
    actor: Option<&'a User>,
    target: Option<&'a User>,
    subject: Option<String>,
    ip: &'static str,
    user_agent: &'static str,
    hours_ago: i64,
    metadata: Value,
}

/// Standalone seeder so tests and `db:seed --seeder=security_events` can create the demo audit trail.
#[seeder(without_events)]
pub async fn security_events() -> laravel::Result<()> {
    let admin = User::first_where(User::email.eq("admin@example.com")).await?;
    let member = User::first_where(User::email.eq("test@example.com")).await?;

    if let (Some(admin), Some(member)) = (admin, member) {
        seed_demo_events(&admin, &member).await?;
    }

    Ok(())
}

/// Seeds a week of demo audit events covering every severity. Skipped when events already exist.
pub async fn seed_demo_events(admin: &User, member: &User) -> laravel::Result<()> {
    if SecurityEvent::query().count().await? > 0 {
        return Ok(());
    }

    let mut samples = vec![
        Sample {
            event: SecurityEventKind::SecuritySeverityChanged,
            actor: Some(admin),
            target: None,
            subject: Some("security_event_severities".to_owned()),
            ip: "203.0.113.10",
            user_agent: BROWSER,
            hours_ago: 1,
            metadata: json!({ "changes": [{ "event": "auth.login_failed", "from": "warning", "to": "high" }] }),
        },
        login_success(admin, "203.0.113.10", 2),
        Sample {
            event: SecurityEventKind::ExportRequested,
            actor: Some(admin),
            target: None,
            subject: Some("users".to_owned()),
            ip: "203.0.113.10",
            user_agent: BROWSER,
            hours_ago: 3,
            metadata: json!({ "export_id": "demo-export-1", "table": "users", "filters": {} }),
        },
        Sample {
            event: SecurityEventKind::ExportCompleted,
            actor: Some(admin),
            target: None,
            subject: Some("users".to_owned()),
            ip: "203.0.113.10",
            user_agent: BROWSER,
            hours_ago: 3,
            metadata: json!({
                "export_id": "demo-export-1",
                "table": "users",
                "row_count": 2,
                "columns": ["id", "name", "email", "created_at"],
                "filters": {},
            }),
        },
        login_success(member, "203.0.113.24", 5),
        Sample {
            event: SecurityEventKind::AuthRateLimited,
            actor: None,
            target: None,
            subject: Some("admin@example.com".to_owned()),
            ip: "198.51.100.77",
            user_agent: SCANNER,
            hours_ago: 6,
            metadata: json!({ "email": "admin@example.com" }),
        },
        Sample {
            event: SecurityEventKind::ExportDenied,
            actor: Some(member),
            target: None,
            subject: Some("users".to_owned()),
            ip: "203.0.113.24",
            user_agent: BROWSER,
            hours_ago: 10,
            metadata: json!({ "table": "users", "reason": "Forbidden" }),
        },
        Sample {
            event: SecurityEventKind::ImpersonationStarted,
            actor: Some(admin),
            target: Some(member),
            subject: Some(member.email.clone()),
            ip: "203.0.113.10",
            user_agent: BROWSER,
            hours_ago: 12,
            metadata: json!({}),
        },
        Sample {
            event: SecurityEventKind::ImpersonationStopped,
            actor: Some(admin),
            target: Some(member),
            subject: Some(member.email.clone()),
            ip: "203.0.113.10",
            user_agent: BROWSER,
            hours_ago: 12,
            metadata: json!({}),
        },
        Sample {
            event: SecurityEventKind::ImportCompleted,
            actor: Some(admin),
            target: None,
            subject: Some("posts".to_owned()),
            ip: "203.0.113.10",
            user_agent: BROWSER,
            hours_ago: 20,
            metadata: json!({ "table": "posts", "total_rows": 12, "imported_count": 10, "failed_count": 2 }),
        },
        Sample {
            event: SecurityEventKind::RoleAssigned,
            actor: Some(admin),
            target: Some(member),
            subject: Some(member.email.clone()),
            ip: "203.0.113.10",
            user_agent: BROWSER,
            hours_ago: 26,
            metadata: json!({ "previous_roles": [], "roles": ["member"] }),
        },
        Sample {
            event: SecurityEventKind::RolePermissionsChanged,
            actor: Some(admin),
            target: None,
            subject: Some("editor".to_owned()),
            ip: "203.0.113.10",
            user_agent: BROWSER,
            hours_ago: 28,
            metadata: json!({
                "previous_permissions": ["roles.view"],
                "permissions": ["roles.view", "posts.manage"],
            }),
        },
        Sample {
            event: SecurityEventKind::UserCreated,
            actor: Some(admin),
            target: Some(member),
            subject: Some(member.email.clone()),
            ip: "203.0.113.10",
            user_agent: BROWSER,
            hours_ago: 72,
            metadata: json!({}),
        },
    ];

    for (route, hours_ago) in [("GET /security", 8), ("GET /roles", 30), ("GET /users/export", 50)] {
        samples.push(Sample {
            event: SecurityEventKind::AuthzDenied,
            actor: Some(member),
            target: None,
            subject: Some(route.to_owned()),
            ip: "203.0.113.24",
            user_agent: BROWSER,
            hours_ago,
            metadata: json!({ "reason": "Forbidden" }),
        });
    }

    for attempt in 0..5 {
        samples.push(Sample {
            event: SecurityEventKind::AuthLoginFailed,
            actor: None,
            target: None,
            subject: Some("admin@example.com".to_owned()),
            ip: "198.51.100.77",
            user_agent: SCANNER,
            hours_ago: 7 + attempt / 3,
            metadata: json!({ "email": "admin@example.com" }),
        });
    }

    for day in 1..=5 {
        samples.push(login_success(
            if day % 2 == 0 { member } else { admin },
            "203.0.113.10",
            24 * day + 4,
        ));
    }

    for sample in samples {
        create!(SecurityEvent {
            event: sample.event.as_str(),
            severity: sample.event.default_severity().as_str(),
            user_id: sample.actor.map(|user| user.id),
            target_user_id: sample.target.map(|user| user.id),
            subject: sample.subject,
            ip: Some(sample.ip.to_owned()),
            user_agent: Some(sample.user_agent.to_owned()),
            metadata: sample.metadata,
            created_at: laravel::now().minus(sample.hours_ago.hours()).timestamp(),
        })
        .await?;
    }

    Ok(())
}

fn login_success<'a>(user: &'a User, ip: &'static str, hours_ago: i64) -> Sample<'a> {
    Sample {
        event: SecurityEventKind::AuthLoginSucceeded,
        actor: Some(user),
        target: None,
        subject: Some(user.email.clone()),
        ip,
        user_agent: BROWSER,
        hours_ago,
        metadata: json!({}),
    }
}
