use laravel::auth::Authenticated;
use laravel::http::Download;
use laravel::prelude::*;
use serde_json::json;

use crate::config::security::Security;
use crate::http::table::TableQuery;
use crate::models::{Role, SecurityEvent, SecurityEventKind, User, UserPolicy};
use crate::support::csv;

const COLUMNS: &[&str] = &["id", "name", "email_masked", "verified", "roles", "created_at"];

pub async fn index(
    Authenticated(user): Authenticated<User>,
    Query(table): Query<TableQuery>,
    request: Request,
) -> laravel::Result<Download> {
    let export_id = laravel::str::uuid7().to_string();
    let filters = json!({
        "search": table.search.as_deref(),
        "sort": table.sort.as_deref(),
        "direction": table.direction,
    });

    SecurityEvent::record(SecurityEventKind::ExportRequested)
        .user(&user)
        .subject("users")
        .request(&request)
        .metadata(json!({
            "export_id": &export_id,
            "table": "users",
            "row_count": 0,
            "columns": COLUMNS,
            "filters": &filters,
        }))
        .dispatch()
        .await?;

    if !user.can(UserPolicy::export, ()).await? {
        SecurityEvent::record(SecurityEventKind::ExportDenied)
            .user(&user)
            .subject("users")
            .request(&request)
            .metadata(json!({
                "export_id": &export_id,
                "table": "users",
                "row_count": 0,
                "columns": COLUMNS,
                "filters": &filters,
                "reason": "unauthorized",
            }))
            .dispatch()
            .await?;

        laravel::abort!(403, "You are not authorized to export users.");
    }

    let mut query = User::query();

    if let Some(term) = table.search.as_deref() {
        query = query.filter(
            User::name.contains(term)
                | User::email.contains(term)
                | User::roles.exists_where(Role::name.contains(term)),
        );
    }

    let row_count = query.clone().count().await?;
    let max_rows = {
        let config = laravel::config();
        config.section::<Security>().export_max_rows
    };

    if row_count > max_rows {
        SecurityEvent::record(SecurityEventKind::ExportDenied)
            .user(&user)
            .subject("users")
            .request(&request)
            .metadata(json!({
                "export_id": &export_id,
                "table": "users",
                "row_count": row_count,
                "columns": COLUMNS,
                "filters": &filters,
                "reason": "row_limit_exceeded",
                "max_rows": max_rows,
            }))
            .dispatch()
            .await?;

        laravel::abort!(
            422,
            format!(
                "Export exceeds maximum limit of {max_rows} rows ({row_count} matched). Narrow your filters and try again."
            )
        );
    }

    if let Some(order) = table.order(&["name", "email", "created_at"]) {
        query = query.order_by(order);
    }

    let users = query
        .with(User::roles)
        .order_by(User::id.asc())
        .limit(max_rows)
        .get()
        .await?;

    let rows: Vec<Vec<String>> = users
        .into_iter()
        .map(|record| {
            let role_names: Vec<&str> = record.roles.iter().map(|role| role.name.as_str()).collect();
            vec![
                record.id.to_string(),
                record.name,
                csv::mask_email(&record.email),
                record.email_verified_at.is_some().to_string(),
                role_names.join("; "),
                record.created_at.to_string(),
            ]
        })
        .collect();

    let content = csv::write_csv(COLUMNS, &rows);

    SecurityEvent::record(SecurityEventKind::ExportCompleted)
        .user(&user)
        .subject("users")
        .request(&request)
        .metadata(json!({
            "export_id": &export_id,
            "table": "users",
            "row_count": rows.len(),
            "columns": COLUMNS,
            "filters": &filters,
        }))
        .dispatch()
        .await?;

    Ok(Download::new("users-export.csv", content).with_header("x-export-id", export_id))
}
