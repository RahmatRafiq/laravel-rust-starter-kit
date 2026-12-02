use laravel::auth::Authenticated;
use laravel::model::update;
use laravel::prelude::*;
use laravel::time::Timestamp;

use crate::models::{Post, PostPolicy, User};

pub async fn store(Authenticated(user): Authenticated<User>, mut post: Post) -> laravel::Result<Redirect> {
    user.authorize(PostPolicy::restore, &post).await?;

    update!(post {
        deleted_at: None::<Timestamp>,
    })
    .await?;

    Ok(Redirect::back().with("status", "Post restored."))
}
