use app::models::{Category, Permission, Post, Role, User};
use laravel::model::create;
use laravel::testing::prelude::*;

#[laravel::test]
async fn guests_are_redirected_from_categories_to_login(app: Application) {
    app.get("/categories").await.assert_redirect_to("/login");
    app.get("/categories/create").await.assert_redirect_to("/login");
}

#[laravel::test]
async fn users_can_list_and_create_categories(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    for index in 1..=12 {
        create!(Category {
            name: format!("topic-{index:02}")
        })
        .await?;
    }

    app.get("/categories")
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_inertia()
        .component("categories/Index")
        .has_count("categories.data", 10)
        .equals("categories.total", 12)
        .equals("can_manage", false);

    app.get("/categories?search=topic-07")
        .acting_as(&user)
        .await
        .assert_inertia()
        .has_count("categories.data", 1)
        .equals("categories.data.0.name", "topic-07");

    app.get("/categories/create")
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_inertia()
        .component("categories/Form");

    app.post("/categories")
        .acting_as(&user)
        .json(json!({ "name": "Databases" }))
        .await
        .assert_redirect_to("/categories");

    app.post("/categories")
        .acting_as(&user)
        .header("referer", "/posts/create")
        .json(json!({ "name": "Inline", "inline": true }))
        .await
        .assert_redirect_to("/posts/create");

    app.post("/categories")
        .acting_as(&user)
        .json(json!({ "name": "Databases" }))
        .await
        .assert_invalid(&["name"]);

    app.assert_database_has("categories", json!({ "name": "Databases" }))
        .await;
    app.assert_database_has("categories", json!({ "name": "Inline" })).await;

    Ok(())
}

#[laravel::test]
async fn only_post_managers_can_update_or_delete_categories(app: Application) -> laravel::Result<()> {
    let category = create!(Category { name: "Rust" }).await?;
    let post = create!(Post::factory() { category: &category }).await?;

    let user = User::factory().create().await?;
    app.get(format!("/categories/{}/edit", category.id))
        .acting_as(&user)
        .await
        .assert_forbidden();
    app.patch(format!("/categories/{}", category.id))
        .acting_as(&user)
        .json(json!({ "name": "Hacked" }))
        .await
        .assert_forbidden();
    app.delete(format!("/categories/{}", category.id))
        .acting_as(&user)
        .await
        .assert_forbidden();

    let manage_posts = create!(Permission { name: "posts.manage" }).await?;
    let editor_role = create!(Role { name: "editor" }).await?;
    editor_role.permissions().attach(&manage_posts).await?;
    let editor = User::factory().create().await?;
    editor.roles().attach(&editor_role).await?;

    app.get("/categories")
        .acting_as(&editor)
        .await
        .assert_inertia()
        .equals("can_manage", true);

    app.patch(format!("/categories/{}", category.id))
        .acting_as(&editor)
        .json(json!({ "name": "Rust Lang" }))
        .await
        .assert_redirect_to("/categories");
    app.assert_database_has("categories", json!({ "id": category.id, "name": "Rust Lang" }))
        .await;

    app.delete(format!("/categories/{}", category.id))
        .acting_as(&editor)
        .await
        .assert_redirect();
    app.assert_model_missing(&category).await;
    app.assert_database_has("posts", json!({ "id": post.id, "category_id": null }))
        .await;

    Ok(())
}
