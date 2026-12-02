use laravel::auth::policy;
use laravel::model::{Faker, HasMany, IntoCreate, create, factory, model};
use laravel::time::Timestamp;

use crate::models::{Permission, Post, User};

#[model]
pub struct Category {
    pub id: i64,
    pub name: String,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[has_many]
    pub posts: HasMany<Post>,
}

pub struct CategoryPolicy;

#[policy]
impl CategoryPolicy {
    pub fn view_any(_user: &User) -> bool {
        true
    }

    pub fn create(_user: &User) -> bool {
        true
    }

    // Categories are shared by every post, so only post managers may change them.
    pub async fn update(user: &User) -> laravel::Result<bool> {
        Ok(user.abilities().await?.can(Permission::POSTS_MANAGE))
    }

    pub async fn delete(user: &User) -> laravel::Result<bool> {
        Self::update(user).await
    }
}

#[factory(Category)]
pub struct CategoryFactory;

impl CategoryFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<Category> {
        create!(Category {
            name: fake.unique().word().to_lowercase(),
        })
    }
}
