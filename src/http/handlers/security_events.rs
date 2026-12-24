use std::collections::HashMap;

use laravel::auth::Authenticated;
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use laravel::time::{Timestamp, ToSpan, civil};
use serde::Serialize;
use serde_json::{Value, json};

use crate::http::table::TableQuery;
use crate::models::{SecurityEvent, SecurityEventKind, SecurityEventPolicy, SecurityEventSeverity, Severity, User};

#[laravel::query]
#[derive(Serialize)]
pub struct SecurityEventFilters {
    #[validate(max_length(100))]
    pub event: Option<String>,
    #[validate(max_length(20))]
    pub severity: Option<String>,
    pub user: Option<u64>,
    pub from: Option<civil::Date>,
    pub to: Option<civil::Date>,
}

#[derive(Serialize)]
struct UserSummary {
    id: u64,
    name: String,
    email: String,
}

impl From<&User> for UserSummary {
    fn from(user: &User) -> Self {
        Self {
            id: user.id,
            name: user.name.clone(),
            email: user.email.clone(),
        }
    }
}

#[derive(Serialize)]
struct SecurityEventRow {
    id: u64,
    event: String,
    severity: String,
    user_id: Option<u64>,
    target_user_id: Option<u64>,
    subject: Option<String>,
    ip: Option<String>,
    user_agent: Option<String>,
    metadata: Value,
    context: Option<Value>,
    created_at: Timestamp,
    actor: Option<UserSummary>,
    target_user: Option<UserSummary>,
}

#[derive(Serialize)]
struct SecuritySummary {
    total_24h: u64,
    critical_high_24h: u64,
    warning_24h: u64,
    denied_24h: u64,
    attacks_24h: u64,
}

#[derive(Serialize)]
struct SeverityRule {
    event: &'static str,
    severity: String,
    default_severity: &'static str,
    customized: bool,
}

async fn load_summary() -> laravel::Result<SecuritySummary> {
    let since = laravel::now().minus(24.hours()).timestamp();
    let recent = SecurityEvent::query().filter(SecurityEvent::created_at.ge(since));

    let total_24h = recent.clone().count().await?;
    let critical_high_24h = recent
        .clone()
        .filter(SecurityEvent::severity.is_in([Severity::Critical.as_str(), Severity::High.as_str()]))
        .count()
        .await?;
    let warning_24h = recent
        .clone()
        .filter(SecurityEvent::severity.eq(Severity::Warning.as_str()))
        .count()
        .await?;
    let attacks_24h = recent
        .clone()
        .filter(SecurityEvent::event.starts_with("attack."))
        .count()
        .await?;
    let denied_24h = recent
        .filter(SecurityEvent::event.is_in([
            SecurityEventKind::AuthzDenied.as_str(),
            SecurityEventKind::AuthRateLimited.as_str(),
            SecurityEventKind::ExportDenied.as_str(),
            SecurityEventKind::RequestThrottled.as_str(),
        ]))
        .count()
        .await?;

    Ok(SecuritySummary {
        total_24h,
        critical_high_24h,
        warning_24h,
        denied_24h,
        attacks_24h,
    })
}

async fn load_severity_rules() -> laravel::Result<Vec<SeverityRule>> {
    let overrides: HashMap<String, String> = SecurityEventSeverity::query()
        .get()
        .await?
        .into_iter()
        .filter(|row| Severity::parse(&row.severity).is_some())
        .map(|row| (row.event, row.severity))
        .collect();

    Ok(SecurityEventKind::ALL
        .iter()
        .map(|kind| {
            let event = kind.as_str();
            let default_severity = kind.default_severity().as_str();
            let override_severity = overrides.get(event);
            let customized = override_severity.is_some_and(|value| value != default_severity);
            let severity = override_severity
                .cloned()
                .unwrap_or_else(|| default_severity.to_owned());

            SeverityRule {
                event,
                severity,
                default_severity,
                customized,
            }
        })
        .collect())
}

pub async fn index(
    Authenticated(user): Authenticated<User>,
    Query(filters): Query<SecurityEventFilters>,
    Query(table): Query<TableQuery>,
) -> laravel::Result<Page> {
    user.authorize(SecurityEventPolicy::view_any, ()).await?;

    let mut query = SecurityEvent::query();

    if let Some(event) = filters.event.as_deref().filter(|value| !value.is_empty()) {
        query = query.filter(SecurityEvent::event.eq(event));
    }

    if let Some(severity) = filters.severity.as_deref().filter(|value| !value.is_empty()) {
        query = query.filter(SecurityEvent::severity.eq(severity));
    }

    if let Some(user_id) = filters.user {
        query = query.filter(SecurityEvent::user_id.eq(user_id) | SecurityEvent::target_user_id.eq(user_id));
    }

    if let Some(from) = filters.from {
        let start = from.in_tz("UTC")?.timestamp();
        query = query.filter(SecurityEvent::created_at.ge(start));
    }

    if let Some(to) = filters.to
        && let Ok(next_day) = to.tomorrow()
    {
        let end = next_day.in_tz("UTC")?.timestamp();
        query = query.filter(SecurityEvent::created_at.lt(end));
    }

    if let Some(term) = table.search.as_deref() {
        query = query.filter(
            SecurityEvent::event.contains(term)
                | SecurityEvent::severity.contains(term)
                | SecurityEvent::subject.contains(term)
                | SecurityEvent::ip.contains(term)
                | SecurityEvent::context.path("request_id").eq(term)
                | SecurityEvent::user.exists_where(User::name.contains(term) | User::email.contains(term))
                | SecurityEvent::target_user.exists_where(User::name.contains(term) | User::email.contains(term)),
        );
    }

    if let Some(order) = table.order(&["event", "severity", "created_at", "ip"]) {
        query = query.order_by(order);
    } else {
        query = query.order_by(SecurityEvent::created_at.desc());
    }

    let events = query
        .with((SecurityEvent::user, SecurityEvent::target_user))
        .order_by(SecurityEvent::id.desc())
        .paginate(table.per_page)
        .await?
        .with_query_string()
        .map(|event| SecurityEventRow {
            id: event.id,
            event: event.event,
            severity: event.severity,
            user_id: event.user_id,
            target_user_id: event.target_user_id,
            subject: event.subject,
            ip: event.ip,
            user_agent: event.user_agent,
            metadata: event.metadata,
            context: event.context,
            created_at: event.created_at,
            actor: event.user.as_ref().map(UserSummary::from),
            target_user: event.target_user.as_ref().map(UserSummary::from),
        });

    let users: Vec<UserSummary> = User::query()
        .order_by(User::name.asc())
        .get()
        .await?
        .iter()
        .map(UserSummary::from)
        .collect();

    let summary = load_summary().await?;
    let severity_rules = load_severity_rules().await?;
    let can_manage = user.can(SecurityEventPolicy::manage, ()).await?;

    Ok(inertia::render(
        "security/Index",
        props! {
            events,
            filters,
            table,
            event_types => SecurityEventKind::ALL.iter().map(|kind| kind.as_str()).collect::<Vec<_>>(),
            severities => Severity::ALL.iter().map(|severity| severity.as_str()).collect::<Vec<_>>(),
            severity_rules,
            summary,
            users,
            can => json!({ "manage": can_manage }),
        },
    ))
}
