mod inspire;

use laravel::schedule::{self, Schedule};
use laravel::time::{Dates, ToSpan};
use laravel::{cache, mail};

use crate::config::security::Security;
use crate::mail::SecuritySpikeAlert;
use crate::models::{Post, Role, SecurityEvent, SecurityEventKind, User};

#[schedule::tasks]
fn schedule(schedule: &mut Schedule) {
    schedule
        .call(async || detect_security_spikes().await.map(|_| ()))
        .every_five_minutes();
    schedule
        .call(async || prune_security_events().await.map(|_| ()))
        .daily();
    schedule.call(prune_trashed_posts).daily();
}

pub async fn detect_security_spikes() -> laravel::Result<u64> {
    let (threshold, window_minutes) = {
        let config = laravel::config();
        let security = config.section::<Security>();
        (security.spike_threshold, security.spike_window_minutes)
    };

    if threshold == 0 || window_minutes <= 0 {
        return Ok(0);
    }
    let window_start = laravel::now().minus(window_minutes.minutes()).timestamp();
    let admins = User::query()
        .has_where(User::roles, Role::name.eq(Role::ADMIN))
        .get()
        .await?;

    if admins.is_empty() {
        return Ok(0);
    }

    let mut alerts_sent = 0;

    for kind in SecurityEventKind::ALL
        .iter()
        .copied()
        .filter(|kind| kind.spike_monitored())
    {
        let event = kind.as_str();
        let count = SecurityEvent::query()
            .filter(SecurityEvent::event.eq(event))
            .filter(SecurityEvent::created_at.ge(window_start))
            .count()
            .await?;

        let threshold = kind.spike_threshold(threshold);
        if count < threshold {
            continue;
        }

        let cooldown_key = format!("security:spike_alert:{event}");
        if !cache::add(&cooldown_key, true, window_minutes.minutes()).await? {
            continue;
        }

        mail::to(&admins)
            .queue(SecuritySpikeAlert {
                event: event.to_owned(),
                count,
                threshold,
                window_minutes,
            })
            .await?;

        alerts_sent += 1;
    }

    Ok(alerts_sent)
}

pub async fn prune_security_events() -> laravel::Result<u64> {
    let config = laravel::config();
    let retention_days = config.section::<Security>().retention_days;

    if retention_days <= 0 {
        return Ok(0);
    }

    SecurityEvent::prune(retention_days).await
}

pub async fn prune_trashed_posts() -> laravel::Result<()> {
    Post::prune_trash().await?;

    Ok(())
}
