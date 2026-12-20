use laravel::model::create;
use laravel::queue::{Queueable, job};
use laravel::time::Timestamp;
use serde_json::Value;

use crate::models::{SecurityEvent, sanitize_metadata};

#[derive(Queueable)]
pub struct RecordSecurityEvent {
    pub event: String,
    pub user_id: Option<i64>,
    pub target_user_id: Option<i64>,
    pub subject: Option<String>,
    pub ip: Option<String>,
    pub user_agent: Option<String>,
    pub metadata: Value,
    pub created_at: Timestamp,
}

#[job]
impl RecordSecurityEvent {
    pub async fn handle(self) -> laravel::Result<()> {
        let metadata = sanitize_metadata(self.metadata);

        create!(SecurityEvent {
            event: self.event,
            user_id: self.user_id,
            target_user_id: self.target_user_id,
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
