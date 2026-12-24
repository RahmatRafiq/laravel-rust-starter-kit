use laravel::http::UploadedFile;
use serde::Serialize;
use serde_json::json;

use crate::models::{SecurityEvent, SecurityEventKind};
use crate::support::attack_signatures;

const MAX_FILENAME_CHARS: usize = 255;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CsvTable {
    pub headers: Vec<String>,
    pub rows: Vec<CsvRow>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CsvRow {
    pub line: usize,
    values: Vec<String>,
}

impl CsvRow {
    pub fn get(&self, headers: &[String], name: &str) -> Option<&str> {
        let target = name.trim().to_ascii_lowercase();
        let index = headers.iter().position(|header| header == &target)?;
        self.values.get(index).map(|value| value.trim())
    }
}

#[derive(Debug, Serialize)]
pub struct ImportRowError {
    pub row: usize,
    pub message: String,
}

#[derive(Debug, Serialize)]
pub struct ImportReport {
    pub table: &'static str,
    pub total_rows: usize,
    pub imported_count: usize,
    pub failed_count: usize,
    pub errors: Vec<ImportRowError>,
}

/// Records an upload carrying executable or script content and returns true, so the import can refuse it.
pub async fn record_malicious_upload(file: &UploadedFile, bytes: &[u8], table: &str, actor_id: u64) -> bool {
    let Some(signature) = attack_signatures::inspect_upload(bytes) else {
        return false;
    };
    let filename: String = file.client_name().chars().take(MAX_FILENAME_CHARS).collect();

    SecurityEvent::record(SecurityEventKind::AttackMaliciousUpload)
        .user_id(Some(actor_id))
        .subject(table)
        .metadata(json!({
            "table": table,
            "filename": filename,
            "size": bytes.len(),
            "signature": signature,
        }))
        .dispatch()
        .await;

    true
}

pub fn parse_csv(input: &str) -> Result<CsvTable, String> {
    let content = input.strip_prefix('\u{feff}').unwrap_or(input);
    let mut chars = content.chars().peekable();
    let mut records: Vec<(usize, Vec<String>)> = Vec::new();
    let mut line_number = 1;

    while chars.peek().is_some() {
        let record_line = line_number;
        let mut fields = Vec::new();

        loop {
            let mut field = String::new();
            let quoted = chars.peek() == Some(&'"');

            if quoted {
                chars.next();
                let mut closed = false;

                while let Some(ch) = chars.next() {
                    if ch == '"' {
                        if chars.peek() == Some(&'"') {
                            chars.next();
                            field.push('"');
                        } else {
                            closed = true;
                            break;
                        }
                    } else {
                        if ch == '\n' {
                            line_number += 1;
                        }
                        field.push(ch);
                    }
                }

                if !closed {
                    return Err(format!("Unclosed quoted field starting at row {record_line}."));
                }

                match chars.peek() {
                    Some(',') => {
                        chars.next();
                        fields.push(field);
                    }
                    Some('\r') => {
                        chars.next();
                        if chars.peek() == Some(&'\n') {
                            chars.next();
                        }
                        line_number += 1;
                        fields.push(field);
                        break;
                    }
                    Some('\n') => {
                        chars.next();
                        line_number += 1;
                        fields.push(field);
                        break;
                    }
                    None => {
                        fields.push(field);
                        break;
                    }
                    Some(other) => {
                        return Err(format!(
                            "Unexpected character '{other}' after closing quote at row {record_line}."
                        ));
                    }
                }
            } else {
                let mut ended_row = false;

                while let Some(ch) = chars.next() {
                    match ch {
                        ',' => break,
                        '\r' => {
                            if chars.peek() == Some(&'\n') {
                                chars.next();
                            }
                            line_number += 1;
                            ended_row = true;
                            break;
                        }
                        '\n' => {
                            line_number += 1;
                            ended_row = true;
                            break;
                        }
                        other => field.push(other),
                    }
                }

                fields.push(field);

                if ended_row || chars.peek().is_none() {
                    break;
                }
            }
        }

        records.push((record_line, fields));
    }

    let Some((_, raw_headers)) = records.first().cloned() else {
        return Err("The CSV file is empty.".to_owned());
    };

    let headers: Vec<String> = raw_headers
        .into_iter()
        .map(|header| header.trim().to_ascii_lowercase())
        .collect();

    let rows = records
        .into_iter()
        .skip(1)
        .filter(|(_, values)| values.iter().any(|value| !value.trim().is_empty()))
        .map(|(line, values)| CsvRow { line, values })
        .collect();

    Ok(CsvTable { headers, rows })
}

pub fn write_csv(headers: &[&str], rows: &[Vec<String>]) -> String {
    let mut out = String::new();
    push_row(&mut out, headers.iter().copied());

    for row in rows {
        push_row(&mut out, row.iter().map(String::as_str));
    }

    out
}

/// Masks the local part of an email address (e.g. `admin@example.com` -> `a***@example.com`)...
pub fn mask_email(email: &str) -> String {
    let Some((local, domain)) = email.split_once('@') else {
        return "***".to_owned();
    };
    let prefix = local
        .chars()
        .next()
        .map(|ch| ch.to_string())
        .unwrap_or_else(|| "*".to_owned());

    format!("{prefix}***@{domain}")
}

fn push_row<'a>(out: &mut String, fields: impl Iterator<Item = &'a str>) {
    for (index, field) in fields.enumerate() {
        if index > 0 {
            out.push(',');
        }
        let safe = sanitize_formula_cell(field);
        let needs_quoting = safe.contains([',', '"', '\n', '\r']);
        if needs_quoting {
            out.push('"');
            for ch in safe.chars() {
                if ch == '"' {
                    out.push('"');
                }
                out.push(ch);
            }
            out.push('"');
        } else {
            out.push_str(&safe);
        }
    }
    out.push('\n');
}

/// Prefixes spreadsheet formula triggers to prevent CSV injection when opened in Excel/Sheets...
fn sanitize_formula_cell(value: &str) -> String {
    let trimmed = value.trim_start();
    let starts_with_formula = trimmed
        .chars()
        .next()
        .is_some_and(|ch| matches!(ch, '=' | '+' | '-' | '@' | '\t' | '\r'));

    if starts_with_formula || value.starts_with(['\t', '\r']) {
        format!("'{value}")
    } else {
        value.to_owned()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_quoted_fields_bom_and_crlf() {
        let input = "\u{feff}Name,Email,Note\r\n\"Doe, Jane\",jane@example.com,\"Said \"\"hi\"\"\"\r\n\r\n";
        let table = parse_csv(input).expect("valid csv");

        assert_eq!(table.headers, vec!["name", "email", "note"]);
        assert_eq!(table.rows.len(), 1);
        assert_eq!(table.rows[0].line, 2);
        assert_eq!(table.rows[0].get(&table.headers, "name"), Some("Doe, Jane"));
        assert_eq!(table.rows[0].get(&table.headers, "email"), Some("jane@example.com"));
        assert_eq!(table.rows[0].get(&table.headers, "note"), Some("Said \"hi\""));
    }

    #[test]
    fn rejects_unclosed_quote() {
        let err = parse_csv("name,email\n\"Jane,jane@example.com").expect_err("must fail");
        assert!(err.contains("Unclosed quoted field"));
    }

    #[test]
    fn escapes_formulas_and_quotes_on_write() {
        let rows = vec![vec![
            "=SUM(A1)".to_owned(),
            "hello, \"world\"".to_owned(),
            "+1".to_owned(),
        ]];
        let output = write_csv(&["a", "b", "c"], &rows);

        assert_eq!(output, "a,b,c\n'=SUM(A1),\"hello, \"\"world\"\"\",'+1\n");
    }

    #[test]
    fn masks_emails() {
        assert_eq!(mask_email("admin@example.com"), "a***@example.com");
        assert_eq!(mask_email("a@example.com"), "a***@example.com");
        assert_eq!(mask_email("invalid"), "***");
    }
}
