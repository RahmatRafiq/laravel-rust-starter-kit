use app::models::Post;
use laravel::testing::prelude::*;

#[laravel::test]
async fn pruning_removes_only_posts_trashed_past_the_retention_period(app: Application) -> laravel::Result<()> {
    let active = Post::factory().create().await?;
    let trashed = Post::factory().trashed().create().await?;

    app.travel((Post::TRASH_RETENTION_DAYS - 1).days());
    app::console::prune_trashed_posts().await?;
    app.assert_model_exists(&trashed).await;

    app.travel(2.days());
    app::console::prune_trashed_posts().await?;
    app.assert_model_missing(&trashed).await;
    app.assert_model_exists(&active).await;

    Ok(())
}
