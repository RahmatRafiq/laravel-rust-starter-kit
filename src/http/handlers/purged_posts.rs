use laravel::auth::Authenticated;
use laravel::inertia;
use laravel::prelude::*;

use crate::models::{Post, PostPolicy, User};

pub async fn destroy(Authenticated(user): Authenticated<User>, post: Post) -> laravel::Result<Redirect> {
    user.authorize(PostPolicy::force_delete, &post).await?;

    post.delete().await?;

    inertia::flash(
        "toast",
        serde_json::json!({ "type": "deleted", "message": "Post permanently deleted." }),
    )?;

    Ok(Redirect::back())
}
