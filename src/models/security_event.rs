use std::collections::BTreeMap;

use laravel::auth::policy;
use laravel::model::{BelongsTo, Faker, IntoCreate, create, factory, model};
use laravel::rate_limit::{self, Limit};
use laravel::time::{Dates, Timestamp, ToSpan};
use laravel::{cache, context};
use serde_json::{Map, Value, json};

use crate::config::security::Security;
use crate::jobs::RecordSecurityEvent;
use crate::models::{Permission, User};

const SEVERITIES_CACHE_KEY: &str = "security:severities";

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
    pub id: u64,
    pub event: String,
    #[default]
    pub severity: String,
    pub user_id: Option<u64>,
    pub target_user_id: Option<u64>,
    pub subject: Option<String>,
    pub ip: Option<String>,
    pub user_agent: Option<String>,
    #[default]
    pub metadata: Value,
    pub context: Option<Value>,
    pub created_at: Timestamp,

    #[belongs_to]
    pub user: BelongsTo<Option<User>>,
    #[belongs_to(foreign_key = "target_user_id")]
    pub target_user: BelongsTo<Option<User>>,
}

#[model]
pub struct SecurityEventSeverity {
    pub id: u64,
    pub event: String,
    pub severity: String,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Severity {
    Info,
    Warning,
    High,
    Critical,
}

impl Severity {
    pub const ALL: &'static [Severity] = &[Self::Info, Self::Warning, Self::High, Self::Critical];

    pub fn as_str(self) -> &'static str {
        match self {
            Self::Info => "info",
            Self::Warning => "warning",
            Self::High => "high",
            Self::Critical => "critical",
        }
    }

    pub fn parse(value: &str) -> Option<Severity> {
        Self::ALL.iter().copied().find(|severity| severity.as_str() == value)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SecurityEventKind {
    AuthLoginSucceeded,
    AuthLoginFailed,
    AuthRateLimited,
    AuthRegistered,
    AuthPasswordResetRequested,
    AuthPasswordReset,
    AuthzDenied,
    RoleAssigned,
    RolePermissionsChanged,
    UserCreated,
    UserDeleted,
    ImpersonationStarted,
    ImpersonationStopped,
    ExportRequested,
    ExportCompleted,
    ExportDenied,
    ImportCompleted,
    SecuritySeverityChanged,
    AuthPasswordChanged,
    UserUpdated,
    UserEmailChanged,
    UserAccountDeleted,
    RoleDeleted,
    PermissionCreated,
    RequestThrottled,
    AttackProbe,
    AttackScan,
    AttackSqli,
    AttackXss,
    AttackPathTraversal,
    AttackCommandInjection,
    AttackTemplateInjection,
    AttackScanner,
    AttackCredentialStuffing,
    AttackMaliciousUpload,
}

impl SecurityEventKind {
    pub const ALL: &'static [SecurityEventKind] = &[
        Self::AuthLoginSucceeded,
        Self::AuthLoginFailed,
        Self::AuthRateLimited,
        Self::AuthRegistered,
        Self::AuthPasswordResetRequested,
        Self::AuthPasswordReset,
        Self::AuthzDenied,
        Self::RoleAssigned,
        Self::RolePermissionsChanged,
        Self::UserCreated,
        Self::UserDeleted,
        Self::ImpersonationStarted,
        Self::ImpersonationStopped,
        Self::ExportRequested,
        Self::ExportCompleted,
        Self::ExportDenied,
        Self::ImportCompleted,
        Self::SecuritySeverityChanged,
        Self::AuthPasswordChanged,
        Self::UserUpdated,
        Self::UserEmailChanged,
        Self::UserAccountDeleted,
        Self::RoleDeleted,
        Self::PermissionCreated,
        Self::RequestThrottled,
        Self::AttackProbe,
        Self::AttackScan,
        Self::AttackSqli,
        Self::AttackXss,
        Self::AttackPathTraversal,
        Self::AttackCommandInjection,
        Self::AttackTemplateInjection,
        Self::AttackScanner,
        Self::AttackCredentialStuffing,
        Self::AttackMaliciousUpload,
    ];

    pub fn as_str(self) -> &'static str {
        match self {
            Self::AuthLoginSucceeded => "auth.login_success",
            Self::AuthLoginFailed => "auth.login_failed",
            Self::AuthRateLimited => "auth.rate_limited",
            Self::AuthRegistered => "auth.registered",
            Self::AuthPasswordResetRequested => "auth.password_reset_requested",
            Self::AuthPasswordReset => "auth.password_reset",
            Self::AuthzDenied => "authz.denied",
            Self::RoleAssigned => "role.assigned",
            Self::RolePermissionsChanged => "role.permissions_changed",
            Self::UserCreated => "user.created",
            Self::UserDeleted => "user.deleted",
            Self::ImpersonationStarted => "impersonation.started",
            Self::ImpersonationStopped => "impersonation.stopped",
            Self::ExportRequested => "export.requested",
            Self::ExportCompleted => "export.completed",
            Self::ExportDenied => "export.denied",
            Self::ImportCompleted => "import.completed",
            Self::SecuritySeverityChanged => "security.severity_changed",
            Self::AuthPasswordChanged => "auth.password_changed",
            Self::UserUpdated => "user.updated",
            Self::UserEmailChanged => "user.email_changed",
            Self::UserAccountDeleted => "user.account_deleted",
            Self::RoleDeleted => "role.deleted",
            Self::PermissionCreated => "permission.created",
            Self::RequestThrottled => "request.throttled",
            Self::AttackProbe => "attack.probe",
            Self::AttackScan => "attack.scan",
            Self::AttackSqli => "attack.sqli",
            Self::AttackXss => "attack.xss",
            Self::AttackPathTraversal => "attack.path_traversal",
            Self::AttackCommandInjection => "attack.command_injection",
            Self::AttackTemplateInjection => "attack.template_injection",
            Self::AttackScanner => "attack.scanner",
            Self::AttackCredentialStuffing => "attack.credential_stuffing",
            Self::AttackMaliciousUpload => "attack.malicious_upload",
        }
    }

    pub fn parse(name: &str) -> Option<SecurityEventKind> {
        Self::ALL.iter().copied().find(|kind| kind.as_str() == name)
    }

    pub fn default_severity(self) -> Severity {
        match self {
            Self::RolePermissionsChanged => Severity::Critical,
            Self::AuthzDenied
            | Self::AuthRateLimited
            | Self::ExportDenied
            | Self::SecuritySeverityChanged
            | Self::RoleDeleted
            | Self::AttackProbe
            | Self::AttackSqli
            | Self::AttackPathTraversal
            | Self::AttackCommandInjection
            | Self::AttackTemplateInjection
            | Self::AttackCredentialStuffing
            | Self::AttackMaliciousUpload => Severity::High,
            Self::AuthLoginFailed
            | Self::AuthPasswordReset
            | Self::RoleAssigned
            | Self::UserDeleted
            | Self::ImpersonationStarted
            | Self::AuthPasswordChanged
            | Self::UserEmailChanged
            | Self::UserAccountDeleted
            | Self::PermissionCreated
            | Self::RequestThrottled
            | Self::AttackScan
            | Self::AttackXss
            | Self::AttackScanner => Severity::Warning,
            Self::AuthLoginSucceeded
            | Self::AuthRegistered
            | Self::AuthPasswordResetRequested
            | Self::UserCreated
            | Self::ImpersonationStopped
            | Self::ExportRequested
            | Self::ExportCompleted
            | Self::ImportCompleted
            | Self::UserUpdated => Severity::Info,
        }
    }

    /// How many events within the window raise an alert, given the configured spike threshold.
    pub fn spike_threshold(self, configured: u64) -> u64 {
        match self {
            Self::AttackCredentialStuffing | Self::AttackMaliciousUpload => 1,
            _ => configured,
        }
    }

    pub fn spike_monitored(self) -> bool {
        match self {
            Self::AuthLoginFailed
            | Self::AuthRateLimited
            | Self::AuthzDenied
            | Self::RequestThrottled
            | Self::AttackSqli
            | Self::AttackXss
            | Self::AttackPathTraversal
            | Self::AttackCommandInjection
            | Self::AttackTemplateInjection
            | Self::AttackCredentialStuffing
            | Self::AttackMaliciousUpload => true,
            // Probes and scanners are constant internet background noise, left to the dashboard.
            Self::AttackProbe
            | Self::AttackScan
            | Self::AttackScanner
            | Self::AuthLoginSucceeded
            | Self::AuthRegistered
            | Self::AuthPasswordResetRequested
            | Self::AuthPasswordReset
            | Self::RoleAssigned
            | Self::RolePermissionsChanged
            | Self::UserCreated
            | Self::UserDeleted
            | Self::ImpersonationStarted
            | Self::ImpersonationStopped
            | Self::ExportRequested
            | Self::ExportCompleted
            | Self::ExportDenied
            | Self::ImportCompleted
            | Self::SecuritySeverityChanged
            | Self::AuthPasswordChanged
            | Self::UserUpdated
            | Self::UserEmailChanged
            | Self::UserAccountDeleted
            | Self::RoleDeleted
            | Self::PermissionCreated => false,
        }
    }

    pub fn is_attack(self) -> bool {
        matches!(
            self,
            Self::AttackProbe
                | Self::AttackScan
                | Self::AttackSqli
                | Self::AttackXss
                | Self::AttackPathTraversal
                | Self::AttackCommandInjection
                | Self::AttackTemplateInjection
                | Self::AttackScanner
                | Self::AttackCredentialStuffing
                | Self::AttackMaliciousUpload
        )
    }

    pub fn capped(self) -> bool {
        match self {
            Self::AuthRateLimited
            | Self::AuthzDenied
            | Self::RequestThrottled
            | Self::AttackProbe
            | Self::AttackScan
            | Self::AttackSqli
            | Self::AttackXss
            | Self::AttackPathTraversal
            | Self::AttackCommandInjection
            | Self::AttackTemplateInjection
            | Self::AttackScanner
            | Self::AttackCredentialStuffing
            | Self::AttackMaliciousUpload => true,
            Self::AuthLoginSucceeded
            | Self::AuthLoginFailed
            | Self::AuthRegistered
            | Self::AuthPasswordResetRequested
            | Self::AuthPasswordReset
            | Self::RoleAssigned
            | Self::RolePermissionsChanged
            | Self::UserCreated
            | Self::UserDeleted
            | Self::ImpersonationStarted
            | Self::ImpersonationStopped
            | Self::ExportRequested
            | Self::ExportCompleted
            | Self::ExportDenied
            | Self::ImportCompleted
            | Self::SecuritySeverityChanged
            | Self::AuthPasswordChanged
            | Self::UserUpdated
            | Self::UserEmailChanged
            | Self::UserAccountDeleted
            | Self::RoleDeleted
            | Self::PermissionCreated => false,
        }
    }
}

impl SecurityEvent {
    pub const IP_CONTEXT_KEY: &str = "security.ip";
    pub const IP_NETWORK_CONTEXT_KEY: &str = "security.ip_network";
    pub const USER_AGENT_CONTEXT_KEY: &str = "security.user_agent";
    pub const REQUEST_ID_CONTEXT_KEY: &str = "security.request_id";
    pub const METHOD_CONTEXT_KEY: &str = "security.method";
    pub const ROUTE_CONTEXT_KEY: &str = "security.route";
    pub const IMPERSONATOR_CONTEXT_KEY: &str = "security.impersonator_id";

    pub async fn resolve_severity(kind: SecurityEventKind) -> laravel::Result<Severity> {
        Ok(Self::effective_severities()
            .await?
            .get(kind.as_str())
            .and_then(|severity| Severity::parse(severity))
            .unwrap_or_else(|| kind.default_severity()))
    }

    pub async fn effective_severities() -> laravel::Result<BTreeMap<String, String>> {
        match cache::remember(SEVERITIES_CACHE_KEY, 1.hours(), Self::load_severities).await {
            Ok(map) => Ok(map),
            // A broken cache must not cost an audit row its severity, or the row itself.
            Err(error) => {
                laravel::report(error);
                Self::load_severities().await
            }
        }
    }

    pub(crate) async fn load_severities() -> laravel::Result<BTreeMap<String, String>> {
        let mut map: BTreeMap<String, String> = SecurityEventKind::ALL
            .iter()
            .map(|kind| (kind.as_str().to_owned(), kind.default_severity().as_str().to_owned()))
            .collect();

        for row in SecurityEventSeverity::query().get().await? {
            if Severity::parse(&row.severity).is_some() {
                map.insert(row.event, row.severity);
            }
        }

        Ok(map)
    }

    pub async fn forget_severities() -> laravel::Result<()> {
        cache::forget(SEVERITIES_CACHE_KEY).await?;

        Ok(())
    }

    pub fn record(kind: SecurityEventKind) -> SecurityEventRecorder {
        SecurityEventRecorder {
            kind,
            severity: None,
            user_id: None,
            target_user_id: None,
            subject: None,
            metadata: json!({}),
        }
    }

    pub async fn prune(retention_days: i64) -> laravel::Result<u64> {
        let cutoff = laravel::now().minus(retention_days.days());

        let mut deleted = 0;

        // Short deletes keep a large backlog from holding one long lock while events are still being written.
        loop {
            let ids = SecurityEvent::query()
                .filter(SecurityEvent::created_at.lt(&cutoff))
                .order_by(SecurityEvent::id)
                .limit(1_000)
                .pluck(SecurityEvent::id)
                .await?;

            if ids.is_empty() {
                return Ok(deleted);
            }

            deleted += SecurityEvent::query()
                .filter(SecurityEvent::id.is_in(&ids))
                .delete()
                .await?;
        }
    }
}

pub struct SecurityEventRecorder {
    kind: SecurityEventKind,
    severity: Option<String>,
    user_id: Option<u64>,
    target_user_id: Option<u64>,
    subject: Option<String>,
    metadata: Value,
}

impl SecurityEventRecorder {
    pub fn severity(mut self, severity: Severity) -> Self {
        self.severity = Some(severity.as_str().to_owned());
        self
    }

    pub fn user_id(mut self, user_id: Option<u64>) -> Self {
        self.user_id = user_id;
        self
    }

    pub fn user(mut self, user: &User) -> Self {
        self.user_id = Some(user.id);
        self
    }

    pub fn target_user_id(mut self, target_user_id: Option<u64>) -> Self {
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

    pub fn metadata(mut self, metadata: Value) -> Self {
        self.metadata = metadata;
        self
    }

    pub async fn dispatch(self) {
        let ip = context::get_hidden::<String>(SecurityEvent::IP_CONTEXT_KEY);
        let user_agent = context::get_hidden::<String>(SecurityEvent::USER_AGENT_CONTEXT_KEY);

        if self.kind.capped() && self.over_cap().await {
            return;
        }

        let job = RecordSecurityEvent {
            event: self.kind.as_str().to_owned(),
            severity: self.severity,
            user_id: self.user_id,
            target_user_id: self.target_user_id,
            subject: self.subject,
            ip,
            user_agent,
            metadata: sanitize_metadata(self.metadata),
            context: request_context(),
            created_at: laravel::now().timestamp(),
        };

        if let Err(error) = job.dispatch().await {
            laravel::report(error);
        }
    }

    // Capping at the spike threshold bounds repeats per client network (and subject, outside attacks) while the spike alert still trips.
    async fn over_cap(&self) -> bool {
        let network = context::get_hidden::<String>(SecurityEvent::IP_NETWORK_CONTEXT_KEY);
        let (threshold, window_minutes) = {
            let config = laravel::config();
            let security = config.section::<Security>();
            (security.spike_threshold, security.spike_window_minutes)
        };
        // An attacker picks the subject, so keying attacks on it would let each new path or payload dodge the cap.
        let subject = if self.kind.is_attack() {
            None
        } else {
            self.subject.as_deref()
        };
        let key = format!(
            "security:cap:{}:{}:{}",
            self.kind.as_str(),
            network.as_deref().unwrap_or("-"),
            subject.unwrap_or("-")
        );
        let limit = Limit::per(threshold.max(1) as u32, window_minutes.max(1).minutes());

        match rate_limit::attempt(&key, limit).await {
            Ok(outcome) => outcome.is_err(),
            // A broken limiter must not lose audit data.
            Err(error) => {
                laravel::report(error);
                false
            }
        }
    }
}

fn request_context() -> Option<Value> {
    let request_id = context::get_hidden::<String>(SecurityEvent::REQUEST_ID_CONTEXT_KEY)?;
    let mut map = Map::new();
    map.insert("request_id".to_owned(), json!(request_id));
    map.insert(
        "method".to_owned(),
        json!(context::get_hidden::<String>(SecurityEvent::METHOD_CONTEXT_KEY)),
    );

    if let Some(route) = context::get_hidden::<String>(SecurityEvent::ROUTE_CONTEXT_KEY) {
        map.insert("route".to_owned(), json!(route));
    }

    if let Some(impersonator_id) = context::get_hidden::<u64>(SecurityEvent::IMPERSONATOR_CONTEXT_KEY) {
        map.insert("impersonator_id".to_owned(), json!(impersonator_id));
    }

    Some(Value::Object(map))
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
            event: SecurityEventKind::AuthLoginSucceeded.as_str(),
            severity: Severity::Info.as_str(),
            user_id: None::<u64>,
            target_user_id: None::<u64>,
            subject: None::<String>,
            ip: Some("127.0.0.1".to_owned()),
            user_agent: Some("test-agent".to_owned()),
            metadata: json!({}),
            created_at: laravel::now().timestamp(),
        })
    }
}
