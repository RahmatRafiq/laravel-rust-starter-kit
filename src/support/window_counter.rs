use laravel::cache;
use laravel::time::ToSpan;

/// Counts a hit in a fixed window, returning true only for the one hit that first exceeds `threshold`.
/// A `threshold` of 0 never does.
pub async fn exceeds_once(key: &str, threshold: u64, window_minutes: i64) -> laravel::Result<bool> {
    if threshold == 0 {
        return Ok(false);
    }

    let count = cache::increment_or_add(key, 1, window_minutes.max(1).minutes()).await?;

    Ok(u64::try_from(count).is_ok_and(|count| count == threshold.saturating_add(1)))
}
