use laravel::inertia;
use laravel::model::create;
use laravel::prelude::*;

use crate::models::{Category, CategoryPolicy};

#[laravel::input]
#[validate(authorize(CategoryPolicy::create))]
pub struct StoreCategory {
    #[validate(required, max_length(100), unique(Category::name))]
    name: String,
}

pub async fn store(Valid(form): Valid<StoreCategory>) -> laravel::Result<Redirect> {
    create!(Category { name: &form.name }).await?;

    inertia::flash("toast", "Category created.")?;

    Ok(Redirect::back())
}
