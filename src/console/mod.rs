mod inspire;

use laravel::schedule::{self, Schedule};

use crate::models::Post;

#[schedule::tasks]
fn schedule(schedule: &mut Schedule) {
    schedule.call(prune_trashed_posts).daily();
}

pub async fn prune_trashed_posts() -> laravel::Result<()> {
    Post::prune_trash().await?;

    Ok(())
}
