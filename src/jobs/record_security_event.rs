use laravel::model::create;
use laravel::queue::{Queueable, job};
use laravel::time::Timestamp;
use serde_json::{Value, json};

use crate::models::{SecurityEvent, SecurityEventKind, Severity, User, sanitize_metadata};

#[derive(Queueable)]
pub struct RecordSecurityEvent {
    pub event: String,
    pub severity: Option<String>,
    pub user_id: Option<u64>,
    pub target_user_id: Option<u64>,
    pub subject: Option<String>,
    pub ip: Option<String>,
    pub user_agent: Option<String>,
    pub metadata: Value,
    pub created_at: Timestamp,
}

#[job]
impl RecordSecurityEvent {
    pub async fn handle(self) -> laravel::Result<()> {
        let mut metadata = sanitize_metadata(self.metadata);
        let ids: Vec<u64> = [self.user_id, self.target_user_id].into_iter().flatten().collect();
        let existing: Vec<u64> = User::query()
            .filter(User::id.is_in(ids))
            .get()
            .await?
            .iter()
            .map(|user| user.id)
            .collect();
        let user_id = keep_existing_user_id(self.user_id, &existing, "original_user_id", &mut metadata);
        let target_user_id =
            keep_existing_user_id(self.target_user_id, &existing, "original_target_user_id", &mut metadata);
        let severity = match self.severity.as_deref().and_then(Severity::parse) {
            Some(severity) => severity,
            None => match SecurityEventKind::parse(&self.event) {
                Some(kind) => SecurityEvent::resolve_severity(kind).await?,
                None => Severity::Info,
            },
        };

        create!(SecurityEvent {
            event: self.event,
            severity: severity.as_str(),
            user_id,
            target_user_id,
            subject: self.subject,
            ip: self.ip,
            user_agent: self.user_agent,
            metadata,
            created_at: self.created_at,
        })
        .await?;

        Ok(())
    }
}

/// Clears FK IDs if the user was deleted before this queued job ran, keeping the ID in metadata...
fn keep_existing_user_id(id: Option<u64>, existing: &[u64], fallback_key: &str, metadata: &mut Value) -> Option<u64> {
    let id = id?;

    if existing.contains(&id) {
        return Some(id);
    }

    if let Some(map) = metadata.as_object_mut() {
        map.entry(fallback_key.to_owned()).or_insert_with(|| json!(id));
    }

    None
}
