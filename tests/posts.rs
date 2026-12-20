use app::models::{Category, Post, User};
use laravel::model::create;
use laravel::testing::prelude::*;

#[laravel::test]
async fn guests_are_redirected_from_posts_to_login(app: Application) {
    app.get("/posts").await.assert_redirect_to("/login");
    app.get("/posts/create").await.assert_redirect_to("/login");
}

#[laravel::test]
async fn posts_index_filters_active_trashed_and_all_views(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let active = create!(Post::factory() { user: &user, title: "Active Post" }).await?;
    let trashed = create!(Post::factory().trashed() { user: &user, title: "Trashed Post" }).await?;

    app.get("/posts")
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_inertia()
        .component("posts/Index")
        .equals("filters.view", "active")
        .equals("counts.active", 1)
        .equals("counts.trashed", 1)
        .equals("counts.all", 2)
        .has_count("posts.data", 1)
        .equals("posts.data.0.id", active.id);

    app.get("/posts?view=trashed")
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_inertia()
        .equals("filters.view", "trashed")
        .has_count("posts.data", 1)
        .equals("posts.data.0.id", trashed.id);

    app.get("/posts?view=all")
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_inertia()
        .equals("filters.view", "all")
        .has_count("posts.data", 2);

    Ok(())
}

#[laravel::test]
async fn posts_index_paginates_searches_and_sorts_on_the_server(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    for index in 1..=25 {
        create!(Post::factory() { user: &user, title: format!("Post {index:02}") }).await?;
    }
    let needle = create!(Post::factory() { user: &user, title: "Rust Pagination Guide" }).await?;

    app.get("/posts")
        .acting_as(&user)
        .await
        .assert_inertia()
        .has_count("posts.data", 10)
        .equals("posts.total", 26)
        .equals("posts.per_page", 10)
        .equals("table.per_page", 10);

    app.get("/posts?per_page=20&page=2")
        .acting_as(&user)
        .await
        .assert_inertia()
        .has_count("posts.data", 6)
        .equals("posts.current_page", 2);

    app.get("/posts?per_page=500")
        .acting_as(&user)
        .await
        .assert_inertia()
        .equals("posts.per_page", 10);

    app.get("/posts?search=pagination")
        .acting_as(&user)
        .await
        .assert_inertia()
        .has_count("posts.data", 1)
        .equals("posts.data.0.id", needle.id);

    app.get("/posts?sort=title&direction=asc")
        .acting_as(&user)
        .await
        .assert_inertia()
        .equals("posts.data.0.title", "Post 01");

    app.get("/posts?sort=body;drop&direction=asc")
        .acting_as(&user)
        .await
        .assert_inertia()
        .equals("posts.data.0.id", needle.id);

    Ok(())
}

#[laravel::test]
async fn users_can_create_categories_inline_and_create_posts(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.post("/categories")
        .acting_as(&user)
        .json(json!({ "name": "WebGPU" }))
        .await
        .assert_redirect();

    let category = Category::first_where(Category::name.eq("WebGPU"))
        .await?
        .expect("category created");

    app.get("/posts/create")
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_inertia()
        .component("posts/Form")
        .equals("post", serde_json::Value::Null)
        .has_count("categories", 1);

    let created = app
        .post("/posts")
        .acting_as(&user)
        .json(json!({
            "title": "Hello WebGPU",
            "body": "Terrain rendering in browser.",
            "category_id": category.id,
            "published": true,
        }))
        .await;
    created.assert_redirect_to("/posts");

    app.get("/posts")
        .acting_as(&user)
        .with_cookies_from(&created)
        .await
        .assert_ok()
        .assert_inertia()
        .flash("toast", "Post created.");

    app.assert_database_has(
        "posts",
        json!({
            "user_id": user.id,
            "category_id": category.id,
            "title": "Hello WebGPU",
            "published": true,
        }),
    )
    .await;

    Ok(())
}

#[laravel::test]
async fn owners_can_update_soft_delete_and_restore_their_posts(app: Application) -> laravel::Result<()> {
    let owner = User::factory().create().await?;
    let other = User::factory().create().await?;
    let post = create!(Post::factory() { user: &owner, title: "Original" }).await?;

    app.get(format!("/posts/{}/edit", post.id))
        .acting_as(&other)
        .await
        .assert_forbidden();

    app.get("/posts/999999/edit").acting_as(&owner).await.assert_not_found();

    app.get(format!("/posts/{}/edit", post.id))
        .acting_as(&owner)
        .await
        .assert_ok()
        .assert_inertia()
        .component("posts/Form")
        .equals("post.id", post.id)
        .equals("post.title", "Original");

    app.patch(format!("/posts/{}", post.id))
        .acting_as(&other)
        .json(json!({ "title": "Hijack", "body": "Nope", "category_id": null, "published": false }))
        .await
        .assert_forbidden();

    app.patch(format!("/posts/{}", post.id))
        .acting_as(&owner)
        .json(json!({ "title": "Updated", "body": "New body", "category_id": null, "published": false }))
        .await
        .assert_redirect_to("/posts");

    let updated = Post::find_or_fail(post.id).await?;
    assert_eq!(updated.title, "Updated");
    assert!(!updated.published);

    let soft_deleted = app.delete(format!("/posts/{}", post.id)).acting_as(&owner).await;
    soft_deleted.assert_redirect();

    app.get("/posts")
        .acting_as(&owner)
        .with_cookies_from(&soft_deleted)
        .await
        .assert_ok()
        .assert_inertia()
        .flash("toast.type", "warning")
        .flash("toast.message", "Post moved to trash.");

    let trashed = Post::find_or_fail(post.id).await?;
    assert!(trashed.deleted_at.is_some());

    app.get(format!("/posts/{}/edit", post.id))
        .acting_as(&owner)
        .await
        .assert_forbidden();

    app.patch(format!("/posts/{}", post.id))
        .acting_as(&owner)
        .json(json!({ "title": "Edit Trashed", "body": "Blocked", "category_id": null, "published": true }))
        .await
        .assert_forbidden();

    app.post(format!("/posts/{}/restore", post.id))
        .acting_as(&other)
        .await
        .assert_forbidden();

    app.post(format!("/posts/{}/restore", post.id))
        .acting_as(&owner)
        .await
        .assert_redirect();

    let restored = Post::find_or_fail(post.id).await?;
    assert!(restored.deleted_at.is_none());

    Ok(())
}

#[laravel::test]
async fn only_admins_can_force_delete_trashed_posts(app: Application) -> laravel::Result<()> {
    let owner = User::factory().create().await?;
    let admin = User::factory().admin().create().await?;
    let active_post = create!(Post::factory() { user: &owner }).await?;
    let trashed_post = create!(Post::factory().trashed() { user: &owner }).await?;

    app.delete(format!("/posts/{}/force", active_post.id))
        .acting_as(&admin)
        .await
        .assert_forbidden();

    app.delete(format!("/posts/{}/force", trashed_post.id))
        .acting_as(&owner)
        .await
        .assert_forbidden();

    let force_deleted = app
        .delete(format!("/posts/{}/force", trashed_post.id))
        .acting_as(&admin)
        .await;
    force_deleted.assert_redirect();

    app.get("/posts")
        .acting_as(&admin)
        .with_cookies_from(&force_deleted)
        .await
        .assert_ok()
        .assert_inertia()
        .flash("toast.type", "deleted")
        .flash("toast.message", "Post permanently deleted.");

    app.assert_model_missing(&trashed_post).await;

    Ok(())
}

#[laravel::test]
async fn drafts_and_trash_are_only_visible_to_their_author_or_post_managers(app: Application) -> laravel::Result<()> {
    let author = User::factory().create().await?;
    let reader = User::factory().create().await?;
    let admin = User::factory().admin().create().await?;

    let published = create!(Post::factory() { user: &author, title: "Published" }).await?;
    create!(Post::factory().draft() { user: &author, title: "Draft" }).await?;
    create!(Post::factory().trashed() { user: &author, title: "Trashed" }).await?;

    app.get("/posts?view=all")
        .acting_as(&reader)
        .await
        .assert_inertia()
        .has_count("posts.data", 1)
        .equals("posts.data.0.id", published.id)
        .equals("counts.active", 1)
        .equals("counts.trashed", 0)
        .missing("posts.data.0.author.email");

    app.get("/posts?view=all")
        .acting_as(&author)
        .await
        .assert_inertia()
        .has_count("posts.data", 3)
        .equals("counts.active", 2)
        .equals("counts.trashed", 1);

    app.get("/posts?view=all")
        .acting_as(&admin)
        .await
        .assert_inertia()
        .has_count("posts.data", 3);

    Ok(())
}

#[laravel::test]
async fn posts_index_supports_status_search_and_updates_trash_counts(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let published = create!(Post::factory() { user: &user, title: "Alpha note" }).await?;
    let draft = create!(Post::factory().draft() { user: &user, title: "Beta note" }).await?;
    let trashed = create!(Post::factory().trashed() { user: &user, title: "Gamma note" }).await?;

    app.get("/posts?view=all&search=draft")
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_inertia()
        .has_count("posts.data", 1)
        .equals("posts.data.0.id", draft.id);

    app.get("/posts?view=all&search=published")
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_inertia()
        .has_count("posts.data", 1)
        .equals("posts.data.0.id", published.id);

    app.get("/posts?view=all&search=trashed")
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_inertia()
        .has_count("posts.data", 1)
        .equals("posts.data.0.id", trashed.id);

    app.delete(format!("/posts/{}", published.id))
        .acting_as(&user)
        .await
        .assert_redirect();

    app.get("/posts")
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_inertia()
        .equals("counts.active", 1)
        .equals("counts.trashed", 2)
        .equals("counts.all", 3);

    app.get("/posts?view=trashed")
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_inertia()
        .has_count("posts.data", 2);

    Ok(())
}
