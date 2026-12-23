use app::models::{Category, Permission, Post, Role, SecurityEvent, SecurityEventKind, User};
use laravel::http::client::Attachment;
use laravel::mail;
use laravel::model::create;
use laravel::testing::prelude::*;

fn small_export_limit_app() -> Application {
    app::testing::configure()
        .with_env("SECURITY_EXPORT_MAX_ROWS", "2")
        .create()
}

#[laravel::test]
async fn users_without_export_permission_receive_forbidden_and_a_requested_audit_event(
    app: Application,
) -> laravel::Result<()> {
    let member = User::factory().create().await?;

    app.get("/users/export").acting_as(&member).await.assert_forbidden();

    app.get("/posts/export").acting_as(&member).await.assert_forbidden();

    let requested = SecurityEvent::query()
        .filter(SecurityEvent::event.eq(SecurityEventKind::ExportRequested.as_str()))
        .get()
        .await?;
    assert_eq!(requested.len(), 2);

    Ok(())
}

#[laravel::test]
async fn unauthorized_export_is_recorded_once_as_an_authorization_denial(app: Application) -> laravel::Result<()> {
    let member = User::factory().create().await?;

    app.get("/posts/export").acting_as(&member).await.assert_forbidden();

    let count = async |kind: SecurityEventKind| {
        SecurityEvent::query()
            .filter(SecurityEvent::event.eq(kind.as_str()))
            .count()
            .await
    };
    assert_eq!(count(SecurityEventKind::AuthzDenied).await?, 1);
    assert_eq!(count(SecurityEventKind::ExportDenied).await?, 0);

    Ok(())
}

#[laravel::test]
async fn authorized_users_can_export_users_csv_with_masked_emails_and_audit_trail(
    app: Application,
) -> laravel::Result<()> {
    let perm = create!(Permission {
        name: Permission::USERS_EXPORT,
    })
    .await?;
    let exporter_role = create!(Role { name: "exporter" }).await?;
    exporter_role.permissions().attach(&perm).await?;

    let exporter = create!(User::factory() {
        name: "Exporter User",
        email: "exporter@example.com",
    })
    .await?;
    exporter.roles().attach(&exporter_role).await?;

    create!(User::factory() {
        name: "=SUM(A1)",
        email: "formula@example.com",
    })
    .await?;

    let response = app.get("/users/export").acting_as(&exporter).await;
    response.assert_ok().assert_header_present("x-export-id");

    let export_id = response.header("x-export-id").expect("x-export-id header").to_owned();
    let body = response.text();
    assert!(body.starts_with("id,name,email_masked,verified,roles,created_at\n"));
    assert!(!body.contains("password"));
    assert!(!body.contains("remember_token"));
    assert!(body.contains("e***@example.com"));
    assert!(!body.contains("exporter@example.com"));
    assert!(body.contains("'=SUM(A1)"));
    assert!(body.contains("f***@example.com"));

    let requested = SecurityEvent::first_where(SecurityEvent::event.eq(SecurityEventKind::ExportRequested.as_str()))
        .await?
        .expect("export.requested recorded");
    assert_eq!(requested.metadata["export_id"], json!(export_id));
    assert_eq!(requested.metadata["table"], json!("users"));

    let completed = SecurityEvent::first_where(SecurityEvent::event.eq(SecurityEventKind::ExportCompleted.as_str()))
        .await?
        .expect("export.completed recorded");
    assert_eq!(completed.user_id, Some(exporter.id));
    assert_eq!(completed.metadata["export_id"], json!(export_id));
    assert_eq!(completed.metadata["table"], json!("users"));
    assert_eq!(completed.metadata["row_count"], json!(2));
    assert!(!completed.metadata.to_string().contains("formula@example.com"));
    assert!(!completed.metadata.to_string().contains("=SUM(A1)"));

    Ok(())
}

#[laravel::test]
async fn posts_export_respects_visibility_filters_and_records_audit_events(app: Application) -> laravel::Result<()> {
    let perm = create!(Permission {
        name: Permission::POSTS_EXPORT,
    })
    .await?;
    let exporter_role = create!(Role { name: "post-exporter" }).await?;
    exporter_role.permissions().attach(&perm).await?;

    let exporter = User::factory().create().await?;
    exporter.roles().attach(&exporter_role).await?;
    let author = User::factory().create().await?;

    create!(Post::factory() {
        user_id: author.id,
        title: "Public Post",
        published: true,
    })
    .await?;
    create!(Post::factory() {
        user_id: author.id,
        title: "Secret Draft",
        published: false,
    })
    .await?;

    let response = app.get("/posts/export?view=all").acting_as(&exporter).await;
    response.assert_ok();

    let csv = response.text();
    assert!(csv.contains("Public Post"));
    assert!(!csv.contains("Secret Draft"));

    let completed = SecurityEvent::first_where(SecurityEvent::event.eq(SecurityEventKind::ExportCompleted.as_str()))
        .await?
        .expect("export.completed recorded");
    assert_eq!(completed.metadata["table"], json!("posts"));
    assert_eq!(completed.metadata["row_count"], json!(1));
    assert!(!completed.metadata.to_string().contains("Public Post"));

    Ok(())
}

#[laravel::test(app = small_export_limit_app)]
async fn export_exceeding_max_rows_is_denied_and_recorded(app: Application) -> laravel::Result<()> {
    let admin = User::factory().admin().create().await?;
    User::factory().count(2).create().await?;

    app.get("/users/export").acting_as(&admin).await.assert_unprocessable();

    let denied = SecurityEvent::first_where(SecurityEvent::event.eq(SecurityEventKind::ExportDenied.as_str()))
        .await?
        .expect("export.denied recorded");
    assert_eq!(denied.metadata["reason"], json!("row_limit_exceeded"));
    assert_eq!(denied.metadata["row_count"], json!(3));

    Ok(())
}

#[laravel::test]
async fn importing_users_csv_validates_per_row_reports_failures_and_audits_completion(
    app: Application,
) -> laravel::Result<()> {
    let _mail = mail::fake();
    let admin = User::factory().admin().create().await?;
    create!(User::factory() {
        email: "existing@example.com",
    })
    .await?;

    let csv = "\
name,email,verified
Alice,alice@example.com,true
,noname@example.com,false
BadEmail,not-an-email,false
Duplicate,existing@example.com,false
Bob,bob@example.com,maybe
Charlie,charlie@example.com,false
";

    let imported = app
        .post("/users/import")
        .acting_as(&admin)
        .attach("file", Attachment::from_data(csv.as_bytes().to_vec(), "users.csv"))
        .await;
    imported.assert_redirect();

    app.assert_database_has("users", json!({ "email": "alice@example.com" }))
        .await;
    app.assert_database_has("users", json!({ "email": "charlie@example.com" }))
        .await;
    app.assert_database_missing("users", json!({ "email": "noname@example.com" }))
        .await;

    app.get("/users")
        .acting_as(&admin)
        .with_cookies_from(&imported)
        .await
        .assert_ok()
        .assert_inertia()
        .flash("import_report.table", "users")
        .flash("import_report.total_rows", 6)
        .flash("import_report.imported_count", 2)
        .flash("import_report.failed_count", 4)
        .flash("import_report.errors.0.row", 3)
        .flash("import_report.errors.1.row", 4)
        .flash("import_report.errors.2.row", 5)
        .flash("import_report.errors.3.row", 6);

    let event = SecurityEvent::first_where(SecurityEvent::event.eq(SecurityEventKind::ImportCompleted.as_str()))
        .await?
        .expect("import.completed recorded");
    assert_eq!(event.user_id, Some(admin.id));
    assert_eq!(event.metadata["table"], json!("users"));
    assert_eq!(event.metadata["imported_count"], json!(2));
    assert_eq!(event.metadata["failed_count"], json!(4));
    assert!(!event.metadata.to_string().contains("alice@example.com"));

    Ok(())
}

#[laravel::test]
async fn importing_posts_csv_validates_per_row_and_records_import_completed(app: Application) -> laravel::Result<()> {
    let author = User::factory().create().await?;

    let csv = "\
title,body,category,published
First Post,\"Hello, world\",ImportedCat,true
,Missing title,Rust,false
Second Post,,Rust,true
Third Post,Valid body,ImportedCat,maybe
";

    let imported = app
        .post("/posts/import")
        .acting_as(&author)
        .attach("file", Attachment::from_data(csv.as_bytes().to_vec(), "posts.csv"))
        .await;
    imported.assert_redirect();

    assert!(Category::first_where(Category::name.eq("ImportedCat")).await?.is_some());
    app.assert_database_has(
        "posts",
        json!({ "user_id": author.id, "title": "First Post", "published": true }),
    )
    .await;

    app.get("/posts")
        .acting_as(&author)
        .with_cookies_from(&imported)
        .await
        .assert_ok()
        .assert_inertia()
        .flash("import_report.table", "posts")
        .flash("import_report.total_rows", 4)
        .flash("import_report.imported_count", 1)
        .flash("import_report.failed_count", 3);

    let event = SecurityEvent::first_where(SecurityEvent::event.eq(SecurityEventKind::ImportCompleted.as_str()))
        .await?
        .expect("import.completed recorded");
    assert_eq!(event.metadata["table"], json!("posts"));
    assert_eq!(event.metadata["imported_count"], json!(1));
    assert_eq!(event.metadata["failed_count"], json!(3));

    Ok(())
}

#[laravel::test]
async fn users_without_create_permission_cannot_import_users_csv(app: Application) -> laravel::Result<()> {
    let member = User::factory().create().await?;
    let csv = "name,email\nSneaky,sneaky@example.com\n";

    app.post("/users/import")
        .acting_as(&member)
        .attach("file", Attachment::from_data(csv.as_bytes().to_vec(), "users.csv"))
        .await
        .assert_forbidden();

    Ok(())
}
