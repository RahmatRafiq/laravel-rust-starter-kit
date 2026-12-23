use std::collections::HashSet;

use laravel::auth::{Authenticated, EmailVerification, Passwords};
use laravel::http::UploadedFile;
use laravel::inertia;
use laravel::model::create;
use laravel::prelude::*;
use laravel::str;
use laravel::validation::invalid;

use crate::config::security::Security;
use crate::events::data_transfer::ImportCompleted;
use crate::models::{User, UserPolicy};
use crate::support::csv::{self, ImportReport, ImportRowError};

#[laravel::input]
#[validate(authorize(UserPolicy::create))]
pub struct ImportUsers {
    #[validate(required, extensions("csv", "txt"), max_kilobytes(2048))]
    file: UploadedFile,
}

pub async fn store(
    Authenticated(actor): Authenticated<User>,
    passwords: Passwords<User>,
    verification: EmailVerification<User>,
    Valid(form): Valid<ImportUsers>,
) -> laravel::Result<Redirect> {
    let bytes = form.file.bytes().await?;
    if csv::record_malicious_upload(&form.file, &bytes, "users", actor.id).await {
        invalid!(file => "The file contains executable or script content and was rejected.");
    }

    let Ok(contents) = String::from_utf8(bytes) else {
        invalid!(file => "The CSV file must be valid UTF-8 text.");
    };

    let table = match csv::parse_csv(&contents) {
        Ok(table) => table,
        Err(message) => invalid!(file => message),
    };

    for required in ["name", "email"] {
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

    let mut existing_emails: HashSet<String> = User::query()
        .get()
        .await?
        .into_iter()
        .map(|user| user.email.to_ascii_lowercase())
        .collect();

    let total_rows = table.rows.len();
    let mut imported_count = 0;
    let mut errors = Vec::new();

    for row in &table.rows {
        let name = row.get(&table.headers, "name").unwrap_or_default();
        let email = row
            .get(&table.headers, "email")
            .unwrap_or_default()
            .to_ascii_lowercase();
        let verified_raw = row.get(&table.headers, "verified").unwrap_or_default();

        if name.is_empty() {
            errors.push(ImportRowError {
                row: row.line,
                message: "Name is required.".to_owned(),
            });
            continue;
        }
        if name.chars().count() > 255 {
            errors.push(ImportRowError {
                row: row.line,
                message: "Name must not exceed 255 characters.".to_owned(),
            });
            continue;
        }
        if !is_valid_email(&email) || email.len() > 255 {
            errors.push(ImportRowError {
                row: row.line,
                message: "A valid email address is required.".to_owned(),
            });
            continue;
        }
        if existing_emails.contains(&email) {
            errors.push(ImportRowError {
                row: row.line,
                message: format!("Email \"{email}\" is already taken."),
            });
            continue;
        }

        let Some(verified) = parse_optional_bool(verified_raw) else {
            errors.push(ImportRowError {
                row: row.line,
                message: format!("Invalid verified value \"{verified_raw}\". Use true or false."),
            });
            continue;
        };

        let user = create!(User {
            name,
            email: &email,
            password: str::password(32),
            email_verified_at: verified.then(laravel::now),
        })
        .await?;

        passwords.send_reset_link(&email).await?;
        if !verified {
            verification.send_link(&user).await?;
        }

        existing_emails.insert(email);
        imported_count += 1;
    }

    let report = ImportReport {
        table: "users",
        total_rows,
        imported_count,
        failed_count: errors.len(),
        errors,
    };

    laravel::event::dispatch(ImportCompleted {
        actor_id: actor.id,
        table: "users".to_owned(),
        total_rows: report.total_rows,
        imported_count: report.imported_count,
        failed_count: report.failed_count,
    })
    .await?;

    let message = format!(
        "Imported {imported_count} of {total_rows} users ({} failed).",
        report.failed_count
    );
    inertia::flash("import_report", &report)?;
    inertia::flash("toast", message)?;

    Ok(Redirect::back())
}

fn is_valid_email(email: &str) -> bool {
    if email.is_empty() || email.contains(char::is_whitespace) {
        return false;
    }

    let Some((local, domain)) = email.split_once('@') else {
        return false;
    };

    !local.is_empty()
        && !domain.contains('@')
        && domain.contains('.')
        && !domain.starts_with('.')
        && !domain.ends_with('.')
}

fn parse_optional_bool(value: &str) -> Option<bool> {
    match value.trim().to_ascii_lowercase().as_str() {
        "" | "false" | "0" | "no" => Some(false),
        "true" | "1" | "yes" => Some(true),
        _ => None,
    }
}
