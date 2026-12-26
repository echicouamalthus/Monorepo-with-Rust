use laravel::db::seeder;

use crate::modules::auth::database::seeders::auth_demo;
use crate::modules::blog::database::seeders::blog_demo;
use crate::modules::rbac::database::seeders::rbac_demo;
use crate::modules::settings::database::seeders::references_demo;
use crate::modules::teams::database::seeders::teams_demo;
use crate::modules::users::database::seeders::users_demo;

#[seeder(default, without_events)]
pub async fn database() -> laravel::Result<()> {
    auth_demo().await?;
    references_demo().await?;
    users_demo().await?;
    teams_demo().await?;
    rbac_demo().await?;
    blog_demo().await?;

    Ok(())
}
