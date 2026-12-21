mod demo;
mod security;

pub use security::security_events;

use laravel::db::seeder;

#[seeder(default, without_events)]
pub async fn database() -> laravel::Result<()> {
    demo::seed_permissions_and_roles().await?;

    let (admin, member) = demo::seed_demo_users().await?;

    if let (Some(admin), Some(member)) = (admin, member) {
        demo::seed_demo_posts(&admin, &member).await?;
        security::seed_demo_events(&admin, &member).await?;
    }

    Ok(())
}
