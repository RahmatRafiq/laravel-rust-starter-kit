use laravel::inertia;
use laravel::model::create;
use laravel::prelude::*;

use crate::models::{Permission, RolePolicy};

#[laravel::input]
#[validate(authorize(RolePolicy::create))]
pub struct StorePermission {
    #[transform(lowercase)]
    #[validate(required, max_length(100), unique(Permission::name))]
    name: String,
    description: Option<String>,
}

pub async fn store(Valid(form): Valid<StorePermission>) -> laravel::Result<Redirect> {
    create!(Permission {
        name: &form.name,
        description: form.description.as_deref(),
    })
    .await?;

    inertia::flash("toast", "Permission created.")?;

    Ok(Redirect::back())
}
