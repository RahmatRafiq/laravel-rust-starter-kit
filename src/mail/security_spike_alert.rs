use laravel::mail::Mailable;

#[derive(Mailable)]
#[mail(subject = "Security Alert: Unusual Activity Detected")]
pub struct SecuritySpikeAlert {
    pub event: String,
    pub count: u64,
    pub threshold: u64,
    pub window_minutes: i64,
}
