use laravel::auth::Authenticated;
use laravel::http::Download;
use laravel::prelude::*;
use serde_json::json;

use crate::config::security::Security;
use crate::http::handlers::posts::{PostFilters, PostView};
use crate::http::table::TableQuery;
use crate::models::{Category, Post, PostPolicy, SecurityEvent, SecurityEventKind, User};
use crate::support::csv;

const COLUMNS: &[&str] = &["id", "title", "category", "author", "status", "created_at"];

pub async fn index(
    Authenticated(user): Authenticated<User>,
    Query(filters): Query<PostFilters>,
    Query(table): Query<TableQuery>,
    request: Request,
) -> laravel::Result<Download> {
    let export_id = laravel::str::uuid7().to_string();
    let filter_summary = json!({
        "view": filters.view,
        "search": table.search.as_deref(),
        "sort": table.sort.as_deref(),
        "direction": table.direction,
    });

    SecurityEvent::record(SecurityEventKind::ExportRequested)
        .user(&user)
        .subject("posts")
        .request(&request)
        .metadata(json!({
            "export_id": &export_id,
            "table": "posts",
            "row_count": 0,
            "columns": COLUMNS,
            "filters": &filter_summary,
        }))
        .dispatch()
        .await?;

    if !user.can(PostPolicy::export, ()).await? {
        SecurityEvent::record(SecurityEventKind::ExportDenied)
            .user(&user)
            .subject("posts")
            .request(&request)
            .metadata(json!({
                "export_id": &export_id,
                "table": "posts",
                "row_count": 0,
                "columns": COLUMNS,
                "filters": &filter_summary,
                "reason": "unauthorized",
            }))
            .dispatch()
            .await?;

        laravel::abort!(403, "You are not authorized to export posts.");
    }

    let sees_unpublished = user.can(PostPolicy::view_unpublished, ()).await?;
    let visible = (!sees_unpublished)
        .then(|| Post::user_id.eq(user.id) | (Post::published.eq(true) & Post::deleted_at.is_null()));

    let mut query = match filters.view {
        PostView::Active => Post::query().filter(Post::deleted_at.is_null()),
        PostView::Trashed => Post::query().filter(Post::deleted_at.is_not_null()),
        PostView::All => Post::query(),
    }
    .filter(visible);

    if let Some(term) = table.search.as_deref() {
        query = query.filter(
            Post::title.contains(term)
                | Post::body.contains(term)
                | Post::user.exists_where(User::name.contains(term))
                | Post::category.exists_where(Category::name.contains(term)),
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
            .subject("posts")
            .request(&request)
            .metadata(json!({
                "export_id": &export_id,
                "table": "posts",
                "row_count": row_count,
                "columns": COLUMNS,
                "filters": &filter_summary,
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

    if let Some(order) = table.order(&["title", "published", "created_at"]) {
        query = query.order_by(order);
    }

    let posts = query
        .with((Post::user, Post::category))
        .order_by(Post::id.desc())
        .limit(max_rows)
        .get()
        .await?;

    let rows: Vec<Vec<String>> = posts
        .into_iter()
        .map(|post| {
            let status = if post.deleted_at.is_some() {
                "trashed"
            } else if post.published {
                "published"
            } else {
                "draft"
            };
            vec![
                post.id.to_string(),
                post.title,
                post.category.as_ref().map(|c| c.name.clone()).unwrap_or_default(),
                post.user.name.clone(),
                status.to_owned(),
                post.created_at.to_string(),
            ]
        })
        .collect();

    let content = csv::write_csv(COLUMNS, &rows);

    SecurityEvent::record(SecurityEventKind::ExportCompleted)
        .user(&user)
        .subject("posts")
        .request(&request)
        .metadata(json!({
            "export_id": &export_id,
            "table": "posts",
            "row_count": rows.len(),
            "columns": COLUMNS,
            "filters": &filter_summary,
        }))
        .dispatch()
        .await?;

    Ok(Download::new("posts-export.csv", content).with_header("x-export-id", export_id))
}
