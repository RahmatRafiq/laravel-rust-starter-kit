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

/// A user's post permissions, loaded once so listing many posts doesn't
/// re-query roles for every row.
pub struct PostAccess {
    user_id: i64,
    manages: bool,
    force_deletes: bool,
}

impl PostAccess {
    pub async fn for_user(user: &User) -> laravel::Result<Self> {
        let admin = user.is_admin().await?;

        Ok(Self {
            user_id: user.id,
            manages: admin || user.has_permission("posts.manage").await?,
            force_deletes: admin || user.has_permission("posts.force_delete").await?,
        })
    }

    pub fn manages(&self) -> bool {
        self.manages
    }

    fn owns_or_manages(&self, post: &Post) -> bool {
        self.user_id == post.user_id || self.manages
    }

    pub fn update(&self, post: &Post) -> Access {
        if post.is_trashed() {
            Access::deny("Restore a trashed post before editing it.")
        } else if self.owns_or_manages(post) {
            Access::allow()
        } else {
            Access::deny("You do not own this post.")
        }
    }

    pub fn delete(&self, post: &Post) -> Access {
        if post.is_trashed() {
            Access::deny("This post is already in trash.")
        } else if self.owns_or_manages(post) {
            Access::allow()
        } else {
            Access::deny("You are not authorized to delete this post.")
        }
    }

    pub fn restore(&self, post: &Post) -> Access {
        if !post.is_trashed() {
            Access::deny("Only trashed posts can be restored.")
        } else if self.owns_or_manages(post) {
            Access::allow()
        } else {
            Access::deny("You are not authorized to restore this post.")
        }
    }

    pub fn force_delete(&self, post: &Post) -> Access {
        if !post.is_trashed() {
            Access::deny("Move the post to trash before permanently deleting it.")
        } else if self.force_deletes {
            Access::allow()
        } else {
            Access::deny("Only administrators may permanently delete posts.")
        }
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
        Ok(PostAccess::for_user(user).await?.update(post))
    }

    pub async fn delete(user: &User, post: &Post) -> laravel::Result<Access> {
        Ok(PostAccess::for_user(user).await?.delete(post))
    }

    pub async fn restore(user: &User, post: &Post) -> laravel::Result<Access> {
        Ok(PostAccess::for_user(user).await?.restore(post))
    }

    pub async fn force_delete(user: &User, post: &Post) -> laravel::Result<Access> {
        Ok(PostAccess::for_user(user).await?.force_delete(post))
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
