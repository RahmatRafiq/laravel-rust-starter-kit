use laravel::event::Event;
use serde_json::Value;

#[derive(Event)]
pub struct ExportRequested {
    pub actor_id: u64,
    pub table: String,
    pub export_id: String,
    pub columns: Vec<String>,
    pub filters: Value,
    pub row_count: u64,
}

#[derive(Event)]
pub struct ExportCompleted {
    pub actor_id: u64,
    pub table: String,
    pub export_id: String,
    pub columns: Vec<String>,
    pub filters: Value,
    pub row_count: u64,
}

/// An export refused for exceeding the row limit. Unauthorized exports are authorization denials.
#[derive(Event)]
pub struct ExportDenied {
    pub actor_id: u64,
    pub table: String,
    pub export_id: String,
    pub columns: Vec<String>,
    pub filters: Value,
    pub row_count: u64,
    pub max_rows: u64,
}

#[derive(Event)]
pub struct ImportCompleted {
    pub actor_id: u64,
    pub table: String,
    pub total_rows: usize,
    pub imported_count: usize,
    pub failed_count: usize,
}
