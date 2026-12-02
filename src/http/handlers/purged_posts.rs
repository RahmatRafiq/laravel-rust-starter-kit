use laravel::auth::Authenticated;
use laravel::prelude::*;

use crate::models::{Post, PostPolicy, User};

pub async fn destroy(Authenticated(user): Authenticated<User>, post: Post) -> laravel::Result<Redirect> {
    user.authorize(PostPolicy::force_delete, &post).await?;

    post.delete().await?;

    Ok(Redirect::back().with("status", "Post permanently deleted."))
}
