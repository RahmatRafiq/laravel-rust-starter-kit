use laravel::config::Section;

#[derive(Debug, Clone, Section)]
pub struct Security {
    #[env("SECURITY_SPIKE_THRESHOLD", default = 20)]
    pub spike_threshold: u64,
    #[env("SECURITY_SPIKE_WINDOW_MINUTES", default = 15)]
    pub spike_window_minutes: i64,
    #[env("SECURITY_RETENTION_DAYS", default = 90)]
    pub retention_days: i64,
}
