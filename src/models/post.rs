use laravel::auth::{Access, policy};
use laravel::model::{BelongsTo, Faker, IntoCreate, create, factory, model};
use laravel::time::{Dates, Timestamp, ToSpan};

use crate::models::{Category, Permission, User};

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
    pub const TRASH_RETENTION_DAYS: i64 = 30;

    /// Permanently deletes posts that have sat in the trash past the retention period.
    pub async fn prune_trash() -> laravel::Result<u64> {
        let cutoff = laravel::now().minus(Self::TRASH_RETENTION_DAYS.days());

        Post::query().filter(Post::deleted_at.lt(cutoff)).delete().await
    }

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

    pub async fn export(user: &User) -> laravel::Result<bool> {
        Ok(user.abilities().await?.can(Permission::POSTS_EXPORT))
    }

    /// Others' drafts and trashed posts.
    pub async fn view_unpublished(user: &User) -> laravel::Result<bool> {
        Ok(user.abilities().await?.can(Permission::POSTS_MANAGE))
    }

    pub async fn update(user: &User, post: &Post) -> laravel::Result<Access> {
        Ok(if post.is_trashed() {
            Access::deny("Restore a trashed post before editing it.")
        } else if Self::owns_or_manages(user, post).await? {
            Access::allow()
        } else {
            Access::deny("You do not own this post.")
        })
    }

    pub async fn delete(user: &User, post: &Post) -> laravel::Result<Access> {
        Ok(if post.is_trashed() {
            Access::deny("This post is already in trash.")
        } else if Self::owns_or_manages(user, post).await? {
            Access::allow()
        } else {
            Access::deny("You are not authorized to delete this post.")
        })
    }

    pub async fn restore(user: &User, post: &Post) -> laravel::Result<Access> {
        Ok(if !post.is_trashed() {
            Access::deny("Only trashed posts can be restored.")
        } else if Self::owns_or_manages(user, post).await? {
            Access::allow()
        } else {
            Access::deny("You are not authorized to restore this post.")
        })
    }

    pub async fn force_delete(user: &User, post: &Post) -> laravel::Result<Access> {
        Ok(if !post.is_trashed() {
            Access::deny("Move the post to trash before permanently deleting it.")
        } else if user.abilities().await?.can(Permission::POSTS_FORCE_DELETE) {
            Access::allow()
        } else {
            Access::deny("Only administrators may permanently delete posts.")
        })
    }
}

impl PostPolicy {
    async fn owns_or_manages(user: &User, post: &Post) -> laravel::Result<bool> {
        Ok(post.user_id == user.id || user.abilities().await?.can(Permission::POSTS_MANAGE))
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
