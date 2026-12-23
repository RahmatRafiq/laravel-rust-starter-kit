use std::collections::HashSet;

use laravel::auth::Authenticated;
use laravel::db;
use laravel::inertia;
use laravel::model::row;
use laravel::prelude::*;
use laravel::validation::invalid;
use serde_json::{Value, json};

use crate::models::{SecurityEvent, SecurityEventKind, SecurityEventPolicy, SecurityEventSeverity, Severity, User};

#[laravel::input]
#[validate(authorize(SecurityEventPolicy::manage))]
pub struct UpdateSecuritySeverities {
    #[validate(required, max_items(100))]
    rules: Vec<SeverityRuleInput>,
}

#[laravel::input]
pub struct SeverityRuleInput {
    #[validate(required, max_length(100))]
    event: String,
    #[validate(required, max_length(20))]
    severity: String,
}

/// Stored override rows may name events that no longer exist, which count as info...
fn default_severity_for(event: &str) -> &'static str {
    SecurityEventKind::parse(event)
        .map_or(Severity::Info, SecurityEventKind::default_severity)
        .as_str()
}

pub async fn update(
    Authenticated(user): Authenticated<User>,
    Valid(form): Valid<UpdateSecuritySeverities>,
) -> laravel::Result<Redirect> {
    let mut seen_events = HashSet::new();

    for (index, rule) in form.rules.iter().enumerate() {
        if SecurityEventKind::parse(&rule.event).is_none() {
            invalid!(format!("rules.{index}.event") => "Unknown security event.");
        }

        if !seen_events.insert(rule.event.as_str()) {
            invalid!(format!("rules.{index}.event") => "Duplicate security event in submission.");
        }

        if Severity::parse(&rule.severity).is_none() {
            invalid!(format!("rules.{index}.severity") => "Severity must be info, warning, high, or critical.");
        }
    }

    let current = SecurityEvent::effective_severities().await?;
    let mut changes: Vec<Value> = Vec::new();
    let mut to_reset: Vec<String> = Vec::new();
    let mut to_upsert = Vec::new();

    for rule in &form.rules {
        let default = default_severity_for(&rule.event);
        let previous = current.get(&rule.event).map(String::as_str).unwrap_or(default);

        if previous != rule.severity {
            changes.push(json!({
                "event": rule.event,
                "from": previous,
                "to": rule.severity,
            }));
        }

        if rule.severity == default {
            to_reset.push(rule.event.clone());
        } else {
            to_upsert.push(row!(SecurityEventSeverity {
                event: rule.event.clone(),
                severity: rule.severity.clone(),
            }));
        }
    }

    db::transaction(async |_| {
        if !to_reset.is_empty() {
            SecurityEventSeverity::query()
                .filter(SecurityEventSeverity::event.is_in(to_reset.iter().map(String::as_str)))
                .delete()
                .await?;
        }

        if !to_upsert.is_empty() {
            SecurityEventSeverity::upsert(
                to_upsert,
                [SecurityEventSeverity::event],
                [SecurityEventSeverity::severity],
            )
            .await?;
        }

        laravel::Result::Ok(())
    })
    .await?;

    if let Err(error) = SecurityEvent::forget_severities().await {
        laravel::report(error);
    }

    if !changes.is_empty() {
        SecurityEvent::record(SecurityEventKind::SecuritySeverityChanged)
            .user(&user)
            .subject("security_event_severities")
            .metadata(json!({ "changes": changes }))
            .dispatch()
            .await;

        inertia::flash("toast", "Security severity rules updated.")?;
    } else {
        inertia::flash("toast", "No severity rules changed.")?;
    }

    Ok(Redirect::to("/security"))
}

pub async fn destroy(Authenticated(user): Authenticated<User>) -> laravel::Result<Redirect> {
    user.authorize(SecurityEventPolicy::manage, ()).await?;

    let existing = SecurityEventSeverity::query()
        .order_by(SecurityEventSeverity::event.asc())
        .get()
        .await?;

    let changes: Vec<Value> = existing
        .iter()
        .map(|item| {
            json!({
                "event": item.event,
                "from": item.severity,
                "to": default_severity_for(&item.event),
            })
        })
        .collect();

    if !changes.is_empty() {
        SecurityEventSeverity::query().delete().await?;
        if let Err(error) = SecurityEvent::forget_severities().await {
            laravel::report(error);
        }

        SecurityEvent::record(SecurityEventKind::SecuritySeverityChanged)
            .user(&user)
            .subject("security_event_severities")
            .metadata(json!({
                "reset_to_defaults": true,
                "changes": changes,
            }))
            .dispatch()
            .await;

        inertia::flash("toast", "Security severity rules reset to defaults.")?;
    } else {
        inertia::flash("toast", "Security severity rules are already using defaults.")?;
    }

    Ok(Redirect::to("/security"))
}
