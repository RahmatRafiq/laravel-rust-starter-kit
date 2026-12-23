use laravel::config::Section;

#[derive(Debug, Clone, Section)]
pub struct Security {
    #[env("SECURITY_SPIKE_THRESHOLD", default = 20)]
    pub spike_threshold: u64,
    #[env("SECURITY_SPIKE_WINDOW_MINUTES", default = 15)]
    pub spike_window_minutes: i64,
    #[env("SECURITY_RETENTION_DAYS", default = 90)]
    pub retention_days: i64,
    #[env("SECURITY_EXPORT_MAX_ROWS", default = 1000)]
    pub export_max_rows: u64,
    #[env("SECURITY_IMPORT_MAX_ROWS", default = 500)]
    pub import_max_rows: usize,
    #[env("SECURITY_SCAN_THRESHOLD", default = 20)]
    pub scan_threshold: u64,
    #[env("SECURITY_SCAN_WINDOW_MINUTES", default = 5)]
    pub scan_window_minutes: i64,
    #[env("SECURITY_STUFFING_THRESHOLD", default = 10)]
    pub stuffing_threshold: u64,
    #[env("SECURITY_STUFFING_WINDOW_MINUTES", default = 10)]
    pub stuffing_window_minutes: i64,
}
