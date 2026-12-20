use laravel::auth::Authenticated;
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use laravel::time::{Timestamp, civil};
use serde::Serialize;
use serde_json::Value;

use crate::http::table::TableQuery;
use crate::models::{SecurityEvent, SecurityEventPolicy, User};

#[laravel::query]
#[derive(Serialize)]
pub struct SecurityEventFilters {
    #[validate(max_length(100))]
    pub event: Option<String>,
    pub user: Option<i64>,
    pub from: Option<civil::Date>,
    pub to: Option<civil::Date>,
}

#[derive(Serialize)]
struct UserSummary {
    id: i64,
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
    id: i64,
    event: String,
    subject: Option<String>,
    ip: Option<String>,
    user_agent: Option<String>,
    metadata: Value,
    created_at: Timestamp,
    actor: Option<UserSummary>,
    target_user: Option<UserSummary>,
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
                | SecurityEvent::subject.contains(term)
                | SecurityEvent::ip.contains(term)
                | SecurityEvent::user.exists_where(User::name.contains(term) | User::email.contains(term))
                | SecurityEvent::target_user.exists_where(User::name.contains(term) | User::email.contains(term)),
        );
    }

    if let Some(order) = table.order(&["event", "created_at", "ip"]) {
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
            subject: event.subject,
            ip: event.ip,
            user_agent: event.user_agent,
            metadata: event.metadata,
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

    Ok(inertia::render(
        "security/Index",
        props! {
            events,
            filters,
            table,
            event_types => SecurityEvent::KNOWN_EVENTS,
            users,
        },
    ))
}
