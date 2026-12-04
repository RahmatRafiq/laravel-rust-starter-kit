use laravel::testing::prelude::*;

#[laravel::test]
async fn the_welcome_page_describes_the_starter_kit(app: Application) {
    app.get("/")
        .await
        .assert_ok()
        .assert_head()
        .title("Laravel for Rust Starter Kit")
        .has("description");
}
