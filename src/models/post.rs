use laravel::auth::{Access, policy};
use laravel::model::{BelongsTo, Faker, IntoCreate, create, factory, model};
use laravel::time::Timestamp;

use crate::models::{Category, User};

#[model]
pub struct Post {
    pub id: i64,
    pub user_id: i64,
    pub category_id: Option<i64>,
    pub title: String,
    pub body: String,
    #[default]
    pub published: bool,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
    pub deleted_at: Option<Timestamp>,

    #[belongs_to]
    pub user: BelongsTo<User>,
    #[belongs_to]
    pub category: BelongsTo<Option<Category>>,
}

impl Post {
    pub fn is_trashed(&self) -> bool {
        self.deleted_at.is_some()
    }
}

pub struct PostPolicy;

#[policy]
impl PostPolicy {
    pub fn view_any(_user: &User) -> bool {
        true
    }

    pub fn create(_user: &User) -> bool {
        true
    }

    pub async fn update(user: &User, post: &Post) -> laravel::Result<Access> {
        if post.is_trashed() {
            return Ok(Access::deny("Restore a trashed post before editing it."));
        }

        if Self::owns_or_manages(user, post).await? {
            Ok(Access::allow())
        } else {
            Ok(Access::deny("You do not own this post."))
        }
    }

    pub async fn delete(user: &User, post: &Post) -> laravel::Result<Access> {
        if post.is_trashed() {
            return Ok(Access::deny("This post is already in trash."));
        }

        if Self::owns_or_manages(user, post).await? {
            Ok(Access::allow())
        } else {
            Ok(Access::deny("You are not authorized to delete this post."))
        }
    }

    pub async fn restore(user: &User, post: &Post) -> laravel::Result<Access> {
        if !post.is_trashed() {
            return Ok(Access::deny("Only trashed posts can be restored."));
        }

        if Self::owns_or_manages(user, post).await? {
            Ok(Access::allow())
        } else {
            Ok(Access::deny("You are not authorized to restore this post."))
        }
    }

    pub async fn force_delete(user: &User, post: &Post) -> laravel::Result<Access> {
        if !post.is_trashed() {
            return Ok(Access::deny("Move the post to trash before permanently deleting it."));
        }

        if user.is_admin().await? || user.has_permission("posts.force_delete").await? {
            Ok(Access::allow())
        } else {
            Ok(Access::deny("Only administrators may permanently delete posts."))
        }
    }
}

impl PostPolicy {
    async fn owns_or_manages(user: &User, post: &Post) -> laravel::Result<bool> {
        Ok(user.id == post.user_id || user.is_admin().await? || user.has_permission("posts.manage").await?)
    }
}

#[factory(Post)]
pub struct PostFactory;

impl PostFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<Post> {
        create!(Post {
            user: User::factory(),
            category: Category::factory(),
            title: fake.sentence(),
            body: fake.paragraphs(2),
            published: true,
        })
    }

    pub fn draft(self) -> Self {
        self.state(|post, _| post.published(false))
    }

    pub fn trashed(self) -> Self {
        self.state(|post, _| post.deleted_at(Some(laravel::now())))
    }
}
