use laravel::auth::Authenticated;
use laravel::inertia::{self, Page, props};
use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::time::Timestamp;
use serde::Serialize;

use crate::http::table::TableQuery;
use crate::models::{Category, CategoryPolicy, User};

#[derive(Serialize)]
struct CategoryRow {
    id: i64,
    name: String,
    posts_count: u64,
    created_at: Timestamp,
}

#[derive(Serialize)]
struct CategoryFormData {
    id: i64,
    name: String,
}

#[laravel::input]
#[validate(authorize(CategoryPolicy::create))]
pub struct StoreCategory {
    #[validate(required, max_length(100), unique(Category::name))]
    name: String,
    #[serde(default)]
    inline: bool,
}

#[laravel::input]
#[validate(authorize(CategoryPolicy::update))]
pub struct UpdateCategory {
    #[validate(required, max_length(100), unique(Category::name, ignore = route("category")))]
    name: String,
}

pub async fn index(Authenticated(user): Authenticated<User>, Query(table): Query<TableQuery>) -> laravel::Result<Page> {
    user.authorize(CategoryPolicy::view_any, ()).await?;

    let mut query = Category::query();

    if let Some(term) = table.search.as_deref() {
        query = query.filter(Category::name.contains(term));
    }

    if let Some(order) = table.order(&["name", "created_at"]) {
        query = query.order_by(order);
    }

    let categories = query
        .with_count(Category::posts)
        .order_by(Category::id.asc())
        .paginate(table.per_page)
        .await?
        .with_query_string()
        .map(|category| CategoryRow {
            posts_count: category.posts.count(),
            id: category.id,
            name: category.name,
            created_at: category.created_at,
        });

    let can_manage = user.can(CategoryPolicy::update, ()).await?;

    Ok(inertia::render(
        "categories/Index",
        props! { categories, table, can_manage },
    ))
}

pub async fn create(Authenticated(user): Authenticated<User>) -> laravel::Result<Page> {
    user.authorize(CategoryPolicy::create, ()).await?;

    Ok(inertia::render(
        "categories/Form",
        props! { category => None::<CategoryFormData> },
    ))
}

pub async fn store(Valid(form): Valid<StoreCategory>) -> laravel::Result<Redirect> {
    create!(Category { name: &form.name }).await?;

    inertia::flash("toast", "Category created.")?;

    if form.inline {
        Ok(Redirect::back())
    } else {
        Ok(redirect!(index))
    }
}

pub async fn edit(Authenticated(user): Authenticated<User>, category: Category) -> laravel::Result<Page> {
    user.authorize(CategoryPolicy::update, ()).await?;

    let category = CategoryFormData {
        id: category.id,
        name: category.name,
    };

    Ok(inertia::render(
        "categories/Form",
        props! { category => Some(category) },
    ))
}

pub async fn update(mut category: Category, Valid(form): Valid<UpdateCategory>) -> laravel::Result<Redirect> {
    update!(category { name: &form.name }).await?;

    inertia::flash("toast", "Category updated.")?;

    Ok(redirect!(index))
}

pub async fn destroy(Authenticated(user): Authenticated<User>, category: Category) -> laravel::Result<Redirect> {
    user.authorize(CategoryPolicy::delete, ()).await?;

    category.delete().await?;

    inertia::flash(
        "toast",
        serde_json::json!({ "type": "deleted", "message": "Category deleted." }),
    )?;

    Ok(Redirect::back())
}
