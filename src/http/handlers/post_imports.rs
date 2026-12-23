use std::collections::HashMap;

use laravel::auth::Authenticated;
use laravel::http::UploadedFile;
use laravel::inertia;
use laravel::model::create;
use laravel::prelude::*;
use laravel::validation::invalid;

use crate::config::security::Security;
use crate::events::data_transfer::ImportCompleted;
use crate::models::{Category, Post, PostPolicy, User};
use crate::support::csv::{self, ImportReport, ImportRowError};

#[laravel::input]
#[validate(authorize(PostPolicy::create))]
pub struct ImportPosts {
    #[validate(required, extensions("csv", "txt"), max_kilobytes(2048))]
    file: UploadedFile,
}

pub async fn store(
    Authenticated(actor): Authenticated<User>,
    Valid(form): Valid<ImportPosts>,
) -> laravel::Result<Redirect> {
    let bytes = form.file.bytes().await?;
    if csv::record_malicious_upload(&form.file, &bytes, "posts", actor.id).await {
        invalid!(file => "The file contains executable or script content and was rejected.");
    }

    let Ok(contents) = String::from_utf8(bytes) else {
        invalid!(file => "The CSV file must be valid UTF-8 text.");
    };

    let table = match csv::parse_csv(&contents) {
        Ok(table) => table,
        Err(message) => invalid!(file => message),
    };

    for required in ["title", "body"] {
        if !table.headers.iter().any(|header| header == required) {
            invalid!(file => format!("Missing required column \"{required}\"."));
        }
    }

    let max_rows = {
        let config = laravel::config();
        config.section::<Security>().import_max_rows
    };

    if table.rows.len() > max_rows {
        invalid!(file => format!("CSV exceeds the maximum limit of {max_rows} rows."));
    }

    let mut categories: HashMap<String, u64> = Category::query()
        .get()
        .await?
        .into_iter()
        .map(|category| (category.name.to_ascii_lowercase(), category.id))
        .collect();

    let total_rows = table.rows.len();
    let mut imported_count = 0;
    let mut errors = Vec::new();

    for row in &table.rows {
        let title = row.get(&table.headers, "title").unwrap_or_default();
        let body = row.get(&table.headers, "body").unwrap_or_default();
        let category_name = row.get(&table.headers, "category").unwrap_or_default();
        let published_raw = row.get(&table.headers, "published").unwrap_or_default();

        if title.is_empty() {
            errors.push(ImportRowError {
                row: row.line,
                message: "Title is required.".to_owned(),
            });
            continue;
        }
        if title.chars().count() > 255 {
            errors.push(ImportRowError {
                row: row.line,
                message: "Title must not exceed 255 characters.".to_owned(),
            });
            continue;
        }
        if body.is_empty() {
            errors.push(ImportRowError {
                row: row.line,
                message: "Body is required.".to_owned(),
            });
            continue;
        }

        let Some(published) = parse_optional_bool(published_raw) else {
            errors.push(ImportRowError {
                row: row.line,
                message: format!("Invalid published value \"{published_raw}\". Use true or false."),
            });
            continue;
        };

        let category_id = if category_name.is_empty() {
            None
        } else {
            let key = category_name.to_ascii_lowercase();
            if let Some(id) = categories.get(&key).copied() {
                Some(id)
            } else if category_name.chars().count() > 100 {
                errors.push(ImportRowError {
                    row: row.line,
                    message: "Category name must not exceed 100 characters.".to_owned(),
                });
                continue;
            } else {
                let category = create!(Category { name: category_name }).await?;
                categories.insert(key, category.id);
                Some(category.id)
            }
        };

        create!(Post {
            user_id: actor.id,
            category_id,
            title,
            body,
            published,
        })
        .await?;

        imported_count += 1;
    }

    let report = ImportReport {
        table: "posts",
        total_rows,
        imported_count,
        failed_count: errors.len(),
        errors,
    };

    laravel::event::dispatch(ImportCompleted {
        actor_id: actor.id,
        table: "posts".to_owned(),
        total_rows: report.total_rows,
        imported_count: report.imported_count,
        failed_count: report.failed_count,
    })
    .await?;

    let message = format!(
        "Imported {imported_count} of {total_rows} posts ({} failed).",
        report.failed_count
    );
    inertia::flash("import_report", &report)?;
    inertia::flash("toast", message)?;

    Ok(Redirect::back())
}

fn parse_optional_bool(value: &str) -> Option<bool> {
    match value.trim().to_ascii_lowercase().as_str() {
        "" | "false" | "0" | "no" => Some(false),
        "true" | "1" | "yes" => Some(true),
        _ => None,
    }
}
