use std::collections::BTreeMap;

use laravel::auth::policy;
use laravel::http::Request;
use laravel::model::{BelongsTo, Faker, IntoCreate, create, factory, model};
use laravel::time::{Dates, Timestamp, ToSpan};
use serde_json::{Map, Value, json};

use crate::jobs::RecordSecurityEvent;
use crate::models::{Permission, User};

const MAX_USER_AGENT_LEN: usize = 512;

const SENSITIVE_KEY_PARTS: &[&str] = &[
    "password",
    "token",
    "secret",
    "cookie",
    "authorization",
    "credential",
    "api_key",
    "csrf",
    "session",
    "raw_body",
];

#[model]
pub struct SecurityEvent {
    pub id: i64,
    pub event: String,
    #[default]
    pub severity: String,
    pub user_id: Option<i64>,
    pub target_user_id: Option<i64>,
    pub subject: Option<String>,
    pub ip: Option<String>,
    pub user_agent: Option<String>,
    #[default]
    pub metadata: Value,
    pub created_at: Timestamp,

    #[belongs_to]
    pub user: BelongsTo<Option<User>>,
    #[belongs_to(foreign_key = "target_user_id")]
    pub target_user: BelongsTo<Option<User>>,
}

#[model]
pub struct SecurityEventSeverity {
    pub id: i64,
    pub event: String,
    pub severity: String,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

impl SecurityEvent {
    pub const AUTH_LOGIN_SUCCESS: &str = "auth.login_success";
    pub const AUTH_LOGIN_FAILED: &str = "auth.login_failed";
    pub const AUTH_RATE_LIMITED: &str = "auth.rate_limited";
    pub const AUTHZ_DENIED: &str = "authz.denied";
    pub const ROLE_ASSIGNED: &str = "role.assigned";
    pub const ROLE_PERMISSIONS_CHANGED: &str = "role.permissions_changed";
    pub const USER_CREATED: &str = "user.created";
    pub const USER_DELETED: &str = "user.deleted";
    pub const IMPERSONATION_STARTED: &str = "impersonation.started";
    pub const IMPERSONATION_STOPPED: &str = "impersonation.stopped";
    pub const EXPORT_REQUESTED: &str = "export.requested";
    pub const EXPORT_COMPLETED: &str = "export.completed";
    pub const EXPORT_DENIED: &str = "export.denied";
    pub const IMPORT_COMPLETED: &str = "import.completed";
    pub const SECURITY_SEVERITY_CHANGED: &str = "security.severity_changed";

    pub const SEVERITY_INFO: &str = "info";
    pub const SEVERITY_WARNING: &str = "warning";
    pub const SEVERITY_HIGH: &str = "high";
    pub const SEVERITY_CRITICAL: &str = "critical";

    pub const SEVERITIES: &[&str] = &[
        Self::SEVERITY_INFO,
        Self::SEVERITY_WARNING,
        Self::SEVERITY_HIGH,
        Self::SEVERITY_CRITICAL,
    ];

    pub const KNOWN_EVENTS: &[&str] = &[
        Self::AUTH_LOGIN_SUCCESS,
        Self::AUTH_LOGIN_FAILED,
        Self::AUTH_RATE_LIMITED,
        Self::AUTHZ_DENIED,
        Self::ROLE_ASSIGNED,
        Self::ROLE_PERMISSIONS_CHANGED,
        Self::USER_CREATED,
        Self::USER_DELETED,
        Self::IMPERSONATION_STARTED,
        Self::IMPERSONATION_STOPPED,
        Self::EXPORT_REQUESTED,
        Self::EXPORT_COMPLETED,
        Self::EXPORT_DENIED,
        Self::IMPORT_COMPLETED,
        Self::SECURITY_SEVERITY_CHANGED,
    ];

    pub const SPIKE_MONITORED_EVENTS: &[&str] = &[Self::AUTH_LOGIN_FAILED, Self::AUTH_RATE_LIMITED, Self::AUTHZ_DENIED];

    pub fn is_valid_severity(severity: &str) -> bool {
        Self::SEVERITIES.contains(&severity)
    }

    pub fn is_known_event(event: &str) -> bool {
        Self::KNOWN_EVENTS.contains(&event)
    }

    pub fn default_severity(event: &str) -> &'static str {
        match event {
            Self::ROLE_PERMISSIONS_CHANGED => Self::SEVERITY_CRITICAL,
            Self::AUTHZ_DENIED
            | Self::AUTH_RATE_LIMITED
            | Self::EXPORT_DENIED
            | Self::SECURITY_SEVERITY_CHANGED => Self::SEVERITY_HIGH,
            Self::AUTH_LOGIN_FAILED | Self::ROLE_ASSIGNED | Self::USER_DELETED | Self::IMPERSONATION_STARTED => {
                Self::SEVERITY_WARNING
            }
            _ => Self::SEVERITY_INFO,
        }
    }

    pub async fn resolve_severity(event: &str) -> laravel::Result<String> {
        if let Some(override_row) =
            SecurityEventSeverity::first_where(SecurityEventSeverity::event.eq(event)).await?
            && Self::is_valid_severity(&override_row.severity)
        {
            return Ok(override_row.severity);
        }

        Ok(Self::default_severity(event).to_owned())
    }

    pub async fn effective_severities() -> laravel::Result<BTreeMap<String, String>> {
        let mut map: BTreeMap<String, String> = Self::KNOWN_EVENTS
            .iter()
            .map(|&event| (event.to_owned(), Self::default_severity(event).to_owned()))
            .collect();

        for row in SecurityEventSeverity::query().get().await? {
            if Self::is_valid_severity(&row.severity) {
                map.insert(row.event, row.severity);
            }
        }

        Ok(map)
    }

    pub fn record(event: impl Into<String>) -> SecurityEventRecorder {
        SecurityEventRecorder {
            event: event.into(),
            severity: None,
            user_id: None,
            target_user_id: None,
            subject: None,
            ip: None,
            user_agent: None,
            metadata: json!({}),
        }
    }

    pub async fn prune(retention_days: i64) -> laravel::Result<u64> {
        let cutoff = laravel::now().minus(retention_days.days());

        SecurityEvent::query()
            .filter(SecurityEvent::created_at.lt(cutoff))
            .delete()
            .await
    }
}

pub struct SecurityEventRecorder {
    event: String,
    severity: Option<String>,
    user_id: Option<i64>,
    target_user_id: Option<i64>,
    subject: Option<String>,
    ip: Option<String>,
    user_agent: Option<String>,
    metadata: Value,
}

impl SecurityEventRecorder {
    pub fn severity(mut self, severity: impl Into<String>) -> Self {
        self.severity = Some(severity.into());
        self
    }

    pub fn user_id(mut self, user_id: Option<i64>) -> Self {
        self.user_id = user_id;
        self
    }

    pub fn user(mut self, user: &User) -> Self {
        self.user_id = Some(user.id);
        self
    }

    pub fn target_user_id(mut self, target_user_id: Option<i64>) -> Self {
        self.target_user_id = target_user_id;
        self
    }

    pub fn target_user(mut self, user: &User) -> Self {
        self.target_user_id = Some(user.id);
        self
    }

    pub fn subject(mut self, subject: impl Into<String>) -> Self {
        self.subject = Some(subject.into());
        self
    }

    pub fn ip(mut self, ip: impl Into<String>) -> Self {
        self.ip = Some(ip.into());
        self
    }

    pub fn user_agent(mut self, user_agent: Option<String>) -> Self {
        self.user_agent = user_agent;
        self
    }

    pub fn request(mut self, request: &Request) -> Self {
        self.ip = Some(request.ip().to_string());
        self.user_agent = request.header("user-agent").map(str::to_owned);
        self
    }

    pub fn metadata(mut self, metadata: Value) -> Self {
        self.metadata = metadata;
        self
    }

    pub async fn dispatch(self) -> laravel::Result<()> {
        let user_agent = self.user_agent.map(|value| truncate_chars(&value, MAX_USER_AGENT_LEN));

        RecordSecurityEvent {
            event: self.event,
            severity: self.severity,
            user_id: self.user_id,
            target_user_id: self.target_user_id,
            subject: self.subject,
            ip: self.ip,
            user_agent,
            metadata: sanitize_metadata(self.metadata),
            created_at: laravel::now().timestamp(),
        }
        .dispatch()
        .await?;

        Ok(())
    }
}

/// Ensures audit metadata is always a JSON object with sensitive keys stripped...
pub(crate) fn sanitize_metadata(value: Value) -> Value {
    match value {
        Value::Object(map) => Value::Object(sanitize_map(map)),
        _ => Value::Object(Map::new()),
    }
}

fn sanitize_map(map: Map<String, Value>) -> Map<String, Value> {
    map.into_iter()
        .filter(|(key, _)| !is_sensitive_key(key))
        .map(|(key, val)| (key, sanitize_value(val)))
        .collect()
}

fn sanitize_value(value: Value) -> Value {
    match value {
        Value::Object(map) => Value::Object(sanitize_map(map)),
        Value::Array(items) => Value::Array(items.into_iter().map(sanitize_value).collect()),
        other => other,
    }
}

fn is_sensitive_key(key: &str) -> bool {
    let lower = key.to_ascii_lowercase();
    lower == "body" || SENSITIVE_KEY_PARTS.iter().any(|part| lower.contains(part))
}

fn truncate_chars(value: &str, max_chars: usize) -> String {
    value.chars().take(max_chars).collect()
}

pub struct SecurityEventPolicy;

#[policy]
impl SecurityEventPolicy {
    pub async fn view_any(user: &User) -> laravel::Result<bool> {
        Ok(user.abilities().await?.can(Permission::SECURITY_VIEW))
    }

    pub async fn manage(user: &User) -> laravel::Result<bool> {
        Ok(user.abilities().await?.can(Permission::SECURITY_MANAGE))
    }
}

#[factory(SecurityEvent)]
pub struct SecurityEventFactory;

impl SecurityEventFactory {
    fn definition(_fake: &mut Faker) -> impl IntoCreate<SecurityEvent> {
        create!(SecurityEvent {
            event: SecurityEvent::AUTH_LOGIN_SUCCESS,
            severity: SecurityEvent::SEVERITY_INFO,
            user_id: None::<i64>,
            target_user_id: None::<i64>,
            subject: None::<String>,
            ip: Some("127.0.0.1".to_owned()),
            user_agent: Some("test-agent".to_owned()),
            metadata: json!({}),
            created_at: laravel::now().timestamp(),
        })
    }
}
