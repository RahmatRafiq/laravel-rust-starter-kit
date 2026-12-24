// These stay synchronous: the framework auth events are not `Queueable`, and a queued listener would only add
// a queue hop before the already-queued recording job.

use laravel::auth::events::{LoginFailed, LoginThrottled, PasswordReset, Registered};
use laravel::cache;
use laravel::context;
use laravel::event::{Event, listener};
use laravel::prelude::*;
use serde_json::json;
use sha2::{Digest, Sha256};

use crate::config::security::Security;
use crate::events::access::{PermissionCreated, RoleDeleted, RolePermissionsChanged, SeverityRulesChanged};
use crate::events::accounts::{
    AccountDeleted, EmailChanged, ImpersonationStarted, ImpersonationStopped, RolesAssigned, UserCreated, UserDeleted,
    UserUpdated,
};
use crate::events::auth::{LoginSucceeded, PasswordChanged, PasswordResetRequested};
use crate::events::data_transfer::{ExportCompleted, ExportDenied, ExportRequested, ImportCompleted};
use crate::models::{SecurityEvent, SecurityEventKind, User};
use crate::support::window_counter;

// Authentication

#[listener]
pub async fn record_login_succeeded(event: Event<LoginSucceeded>) {
    SecurityEvent::record(SecurityEventKind::AuthLoginSucceeded)
        .user_id(Some(event.user_id))
        .subject(&event.email)
        .metadata(json!({ "remember": event.remember }))
        .dispatch()
        .await;
}

#[listener]
pub async fn record_login_failed(event: Event<LoginFailed<User>>) {
    SecurityEvent::record(SecurityEventKind::AuthLoginFailed)
        .user_id(event.user.as_ref().map(|user| user.id))
        .subject(&event.login)
        .metadata(json!({ "email": &event.login }))
        .dispatch()
        .await;

    if let Err(error) = record_credential_stuffing(&event.login).await {
        laravel::report(error);
    }
}

async fn record_credential_stuffing(email: &str) -> laravel::Result<()> {
    let Some(network) = context::get_hidden::<String>(SecurityEvent::IP_NETWORK_CONTEXT_KEY) else {
        return Ok(());
    };
    let (threshold, window_minutes) = {
        let config = laravel::config();
        let security = config.section::<Security>();
        (security.stuffing_threshold, security.stuffing_window_minutes.max(1))
    };

    if threshold == 0 {
        return Ok(());
    }

    // Hashed so a long address cannot overflow the database cache store's key column.
    let digest: String = Sha256::digest(email.to_lowercase())
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect();
    let marker = format!("security:stuffing:{network}:{digest}");
    if !cache::add(&marker, true, window_minutes.minutes()).await? {
        return Ok(());
    }

    if window_counter::exceeds_once(&format!("security:stuffing:{network}"), threshold, window_minutes).await? {
        SecurityEvent::record(SecurityEventKind::AttackCredentialStuffing)
            .subject(network)
            .metadata(json!({
                "distinct_emails": threshold.saturating_add(1),
                "window_minutes": window_minutes,
            }))
            .dispatch()
            .await;
    }

    Ok(())
}

#[listener]
pub async fn record_login_throttled(event: Event<LoginThrottled>) {
    let retry_after_seconds = event.retry_after.as_secs_f64().ceil() as u64;

    SecurityEvent::record(SecurityEventKind::AuthRateLimited)
        .subject(&event.login)
        .metadata(json!({ "email": &event.login, "retry_after_seconds": retry_after_seconds }))
        .dispatch()
        .await;
}

#[listener]
pub async fn record_registered(event: Event<Registered<User>>) {
    SecurityEvent::record(SecurityEventKind::AuthRegistered)
        .user(&event.user)
        .subject(&event.user.email)
        .dispatch()
        .await;
}

#[listener]
pub async fn record_password_reset_requested(event: Event<PasswordResetRequested>) {
    SecurityEvent::record(SecurityEventKind::AuthPasswordResetRequested)
        .subject(&event.email)
        .metadata(json!({ "email": &event.email }))
        .dispatch()
        .await;
}

#[listener]
pub async fn record_password_reset(event: Event<PasswordReset<User>>) {
    SecurityEvent::record(SecurityEventKind::AuthPasswordReset)
        .user(&event.user)
        .subject(&event.user.email)
        .dispatch()
        .await;
}

#[listener]
pub async fn record_password_changed(event: Event<PasswordChanged>) {
    SecurityEvent::record(SecurityEventKind::AuthPasswordChanged)
        .user_id(Some(event.user_id))
        .subject(&event.email)
        .dispatch()
        .await;
}

// Accounts

#[listener]
pub async fn record_user_created(event: Event<UserCreated>) {
    SecurityEvent::record(SecurityEventKind::UserCreated)
        .user_id(Some(event.actor_id))
        .target_user_id(Some(event.user_id))
        .subject(&event.email)
        .metadata(json!({
            "name": &event.name,
            "email": &event.email,
            "verified": event.verified,
        }))
        .dispatch()
        .await;
}

#[listener]
pub async fn record_user_updated(event: Event<UserUpdated>) {
    SecurityEvent::record(SecurityEventKind::UserUpdated)
        .user_id(Some(event.actor_id))
        .target_user_id(Some(event.user_id))
        .subject(&event.email)
        .metadata(json!({ "changed": &event.changed }))
        .dispatch()
        .await;
}

#[listener]
pub async fn record_email_changed(event: Event<EmailChanged>) {
    SecurityEvent::record(SecurityEventKind::UserEmailChanged)
        .user_id(Some(event.actor_id))
        .target_user_id(Some(event.user_id))
        .subject(&event.new_email)
        .metadata(json!({
            "old_email": &event.old_email,
            "new_email": &event.new_email,
        }))
        .dispatch()
        .await;
}

#[listener]
pub async fn record_account_deleted(event: Event<AccountDeleted>) {
    // The job can run before the row is gone, after which the foreign key would null the only trace of the id.
    SecurityEvent::record(SecurityEventKind::UserAccountDeleted)
        .user_id(Some(event.user_id))
        .subject(&event.email)
        .metadata(json!({ "original_user_id": event.user_id, "email": &event.email }))
        .dispatch()
        .await;
}

#[listener]
pub async fn record_user_deleted(event: Event<UserDeleted>) {
    SecurityEvent::record(SecurityEventKind::UserDeleted)
        .user_id(Some(event.actor_id))
        .subject(&event.email)
        .metadata(json!({
            "deleted_user_id": event.user_id,
            "name": &event.name,
            "email": &event.email,
        }))
        .dispatch()
        .await;
}

#[listener]
pub async fn record_roles_assigned(event: Event<RolesAssigned>) {
    SecurityEvent::record(SecurityEventKind::RoleAssigned)
        .user_id(Some(event.actor_id))
        .target_user_id(Some(event.user_id))
        .subject(&event.email)
        .metadata(json!({
            "previous_roles": &event.previous,
            "roles": &event.roles,
        }))
        .dispatch()
        .await;
}

#[listener]
pub async fn record_impersonation_started(event: Event<ImpersonationStarted>) {
    SecurityEvent::record(SecurityEventKind::ImpersonationStarted)
        .user_id(Some(event.impersonator_id))
        .target_user_id(Some(event.target_id))
        .subject(&event.target_email)
        .metadata(json!({
            "impersonator_email": &event.impersonator_email,
            "target_email": &event.target_email,
        }))
        .dispatch()
        .await;
}

#[listener]
pub async fn record_impersonation_stopped(event: Event<ImpersonationStopped>) {
    let metadata = match event.reason.as_deref() {
        None => json!({
            "impersonator_email": &event.impersonator_email,
            "target_email": &event.target_email,
        }),
        Some("logout") => json!({ "reason": "logout" }),
        Some(reason) => json!({ "reason": reason, "target_email": &event.target_email }),
    };

    SecurityEvent::record(SecurityEventKind::ImpersonationStopped)
        .user_id(event.impersonator_id)
        .target_user_id(event.target_id)
        .subject(event.target_email.as_deref().unwrap_or("logout"))
        .metadata(metadata)
        .dispatch()
        .await;
}

// Access control

#[listener]
pub async fn record_role_permissions_changed(event: Event<RolePermissionsChanged>) {
    SecurityEvent::record(SecurityEventKind::RolePermissionsChanged)
        .user_id(Some(event.actor_id))
        .subject(&event.role)
        .metadata(json!({
            "role_id": event.role_id,
            "role": &event.role,
            "previous_permissions": &event.previous,
            "permissions": &event.permissions,
        }))
        .dispatch()
        .await;
}

#[listener]
pub async fn record_role_deleted(event: Event<RoleDeleted>) {
    SecurityEvent::record(SecurityEventKind::RoleDeleted)
        .user_id(Some(event.actor_id))
        .subject(&event.role)
        .metadata(json!({
            "role_id": event.role_id,
            "role": &event.role,
            "permissions": &event.permissions,
        }))
        .dispatch()
        .await;
}

#[listener]
pub async fn record_permission_created(event: Event<PermissionCreated>) {
    SecurityEvent::record(SecurityEventKind::PermissionCreated)
        .user_id(Some(event.actor_id))
        .subject(&event.name)
        .metadata(json!({ "permission_id": event.permission_id, "name": &event.name }))
        .dispatch()
        .await;
}

#[listener]
pub async fn record_severity_rules_changed(event: Event<SeverityRulesChanged>) {
    let metadata = if event.reset_to_defaults {
        json!({ "reset_to_defaults": true, "changes": &event.changes })
    } else {
        json!({ "changes": &event.changes })
    };

    SecurityEvent::record(SecurityEventKind::SecuritySeverityChanged)
        .user_id(Some(event.actor_id))
        .subject("security_event_severities")
        .metadata(metadata)
        .dispatch()
        .await;
}

// Data transfer

#[listener]
pub async fn record_export_requested(event: Event<ExportRequested>) {
    SecurityEvent::record(SecurityEventKind::ExportRequested)
        .user_id(Some(event.actor_id))
        .subject(&event.table)
        .metadata(json!({
            "export_id": &event.export_id,
            "table": &event.table,
            "row_count": event.row_count,
            "columns": &event.columns,
            "filters": &event.filters,
        }))
        .dispatch()
        .await;
}

#[listener]
pub async fn record_export_completed(event: Event<ExportCompleted>) {
    SecurityEvent::record(SecurityEventKind::ExportCompleted)
        .user_id(Some(event.actor_id))
        .subject(&event.table)
        .metadata(json!({
            "export_id": &event.export_id,
            "table": &event.table,
            "row_count": event.row_count,
            "columns": &event.columns,
            "filters": &event.filters,
        }))
        .dispatch()
        .await;
}

#[listener]
pub async fn record_export_denied(event: Event<ExportDenied>) {
    SecurityEvent::record(SecurityEventKind::ExportDenied)
        .user_id(Some(event.actor_id))
        .subject(&event.table)
        .metadata(json!({
            "export_id": &event.export_id,
            "table": &event.table,
            "row_count": event.row_count,
            "columns": &event.columns,
            "filters": &event.filters,
            "reason": "row_limit_exceeded",
            "max_rows": event.max_rows,
        }))
        .dispatch()
        .await;
}

#[listener]
pub async fn record_import_completed(event: Event<ImportCompleted>) {
    SecurityEvent::record(SecurityEventKind::ImportCompleted)
        .user_id(Some(event.actor_id))
        .subject(&event.table)
        .metadata(json!({
            "table": &event.table,
            "total_rows": event.total_rows,
            "imported_count": event.imported_count,
            "failed_count": event.failed_count,
        }))
        .dispatch()
        .await;
}
