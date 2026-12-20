use std::collections::HashMap;

use laravel::auth::Authenticated;
use laravel::inertia::{self, Page, props};
use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::time::Timestamp;
use serde::{Deserialize, Serialize};

use crate::http::table::TableQuery;
use crate::models::{Category, Post, PostPolicy, User};

#[derive(Deserialize, Serialize, Enum, Clone, Copy, PartialEq, Eq, Default)]
#[serde(rename_all = "snake_case")]
pub enum PostView {
    #[default]
    Active,
    Trashed,
    All,
}

#[laravel::query]
#[derive(Serialize)]
pub struct PostFilters {
    #[default]
    pub view: PostView,
}

#[derive(Serialize)]
struct PostAuthor {
    id: i64,
    name: String,
}

#[derive(Serialize)]
struct PostCategory {
    id: i64,
    name: String,
}

#[derive(Serialize, Default)]
struct PostAbilities {
    update: bool,
    delete: bool,
    restore: bool,
    force_delete: bool,
}

#[derive(Serialize)]
struct PostRow {
    id: i64,
    title: String,
    body: String,
    published: bool,
    created_at: Timestamp,
    updated_at: Timestamp,
    deleted_at: Option<Timestamp>,
    author: PostAuthor,
    category: Option<PostCategory>,
    can: PostAbilities,
}

#[derive(Serialize)]
struct PostCounts {
    active: u64,
    trashed: u64,
    all: u64,
}

#[derive(Serialize)]
struct PostFormData {
    id: i64,
    title: String,
    body: String,
    category_id: Option<i64>,
    published: bool,
}

async fn load_categories() -> laravel::Result<Vec<Category>> {
    Category::query().order_by(Category::name.asc()).get().await
}

#[laravel::input]
#[validate(authorize(PostPolicy::create))]
pub struct StorePost {
    #[validate(required, max_length(255))]
    title: String,
    #[validate(required)]
    body: String,
    #[validate(exists(Category::id))]
    category_id: Option<i64>,
    #[serde(default)]
    published: bool,
}

#[laravel::input]
#[validate(authorize(PostPolicy::update, route("post")))]
pub struct UpdatePost {
    #[validate(required, max_length(255))]
    title: String,
    #[validate(required)]
    body: String,
    #[validate(exists(Category::id))]
    category_id: Option<i64>,
    #[serde(default)]
    published: bool,
}

pub async fn index(
    Authenticated(user): Authenticated<User>,
    Query(filters): Query<PostFilters>,
    Query(table): Query<TableQuery>,
) -> laravel::Result<Page> {
    user.authorize(PostPolicy::view_any, ()).await?;

    let sees_unpublished = user.can(PostPolicy::view_unpublished, ()).await?;
    let visible = || {
        (!sees_unpublished).then(|| Post::user_id.eq(user.id) | (Post::published.eq(true) & Post::deleted_at.is_null()))
    };

    let active_count = Post::query()
        .filter(visible())
        .filter(Post::deleted_at.is_null())
        .count()
        .await?;
    let trashed_count = Post::query()
        .filter(visible())
        .filter(Post::deleted_at.is_not_null())
        .count()
        .await?;

    let mut query = match filters.view {
        PostView::Active => Post::query().filter(Post::deleted_at.is_null()),
        PostView::Trashed => Post::query().filter(Post::deleted_at.is_not_null()),
        PostView::All => Post::query(),
    }
    .filter(visible());

    if let Some(term) = table.search.as_deref() {
        let mut condition = Post::title.contains(term)
            | Post::body.contains(term)
            | Post::user.exists_where(User::name.contains(term))
            | Post::category.exists_where(Category::name.contains(term));

        let lower = term.trim().to_ascii_lowercase();
        if lower.len() >= 3 {
            if "published".starts_with(&lower) {
                condition = condition | (Post::published.eq(true) & Post::deleted_at.is_null());
            }
            if "draft".starts_with(&lower) {
                condition = condition | (Post::published.eq(false) & Post::deleted_at.is_null());
            }
            if "trashed".starts_with(&lower) {
                condition = condition | Post::deleted_at.is_not_null();
            }
        }

        query = query.filter(condition);
    }

    if let Some(order) = table.order(&["title", "published", "created_at"]) {
        query = query.order_by(order);
    }

    let posts = query
        .with((Post::user, Post::category))
        .order_by(Post::id.desc())
        .paginate(table.per_page)
        .await?
        .with_query_string();

    let mut abilities = HashMap::new();
    for post in posts.items() {
        abilities.insert(
            post.id,
            PostAbilities {
                update: user.can(PostPolicy::update, post).await?,
                delete: user.can(PostPolicy::delete, post).await?,
                restore: user.can(PostPolicy::restore, post).await?,
                force_delete: user.can(PostPolicy::force_delete, post).await?,
            },
        );
    }

    let posts = posts.map(|post| PostRow {
        can: abilities.remove(&post.id).unwrap_or_default(),
        id: post.id,
        title: post.title,
        body: post.body,
        published: post.published,
        created_at: post.created_at,
        updated_at: post.updated_at,
        deleted_at: post.deleted_at,
        author: PostAuthor {
            id: post.user.id,
            name: post.user.name.clone(),
        },
        category: post.category.as_ref().map(|category| PostCategory {
            id: category.id,
            name: category.name.clone(),
        }),
    });

    let counts = PostCounts {
        active: active_count,
        trashed: trashed_count,
        all: active_count + trashed_count,
    };

    let can = serde_json::json!({
        "create": user.can(PostPolicy::create, ()).await?,
        "export": user.can(PostPolicy::export, ()).await?,
    });

    Ok(inertia::render(
        "posts/Index",
        props! { posts, filters, table, counts, trash_retention_days => Post::TRASH_RETENTION_DAYS, can },
    ))
}

pub async fn create(Authenticated(user): Authenticated<User>) -> laravel::Result<Page> {
    user.authorize(PostPolicy::create, ()).await?;

    let categories = load_categories().await?;

    Ok(inertia::render(
        "posts/Form",
        props! { post => None::<PostFormData>, categories },
    ))
}

pub async fn edit(Authenticated(user): Authenticated<User>, post: Post) -> laravel::Result<Page> {
    user.authorize(PostPolicy::update, &post).await?;

    let categories = load_categories().await?;
    let post = PostFormData {
        id: post.id,
        title: post.title,
        body: post.body,
        category_id: post.category_id,
        published: post.published,
    };

    Ok(inertia::render("posts/Form", props! { post => Some(post), categories }))
}

pub async fn store(
    Authenticated(user): Authenticated<User>,
    Valid(form): Valid<StorePost>,
) -> laravel::Result<Redirect> {
    create!(Post {
        user_id: user.id,
        category_id: form.category_id,
        title: &form.title,
        body: &form.body,
        published: form.published,
    })
    .await?;

    inertia::flash("toast", "Post created.")?;

    Ok(redirect!(index))
}

pub async fn update(mut post: Post, Valid(form): Valid<UpdatePost>) -> laravel::Result<Redirect> {
    update!(post {
        category_id: form.category_id,
        title: &form.title,
        body: &form.body,
        published: form.published,
    })
    .await?;

    inertia::flash("toast", "Post updated.")?;

    Ok(redirect!(index))
}

pub async fn destroy(Authenticated(user): Authenticated<User>, mut post: Post) -> laravel::Result<Redirect> {
    user.authorize(PostPolicy::delete, &post).await?;

    update!(post {
        deleted_at: Some(laravel::now()),
    })
    .await?;

    inertia::flash(
        "toast",
        serde_json::json!({ "type": "warning", "message": "Post moved to trash." }),
    )?;

    Ok(Redirect::back())
}
