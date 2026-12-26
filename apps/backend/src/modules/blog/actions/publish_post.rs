use laravel::model::update;

use crate::modules::auth::User;
use crate::modules::blog::events::PostPublished;
use crate::modules::blog::models::Post;

/// Publie un brouillon et émet `PostPublished`. Un article déjà publié ne change pas.
pub async fn handle(me: &User, post: &mut Post) -> laravel::Result<()> {
    if post.is_published() {
        return Ok(());
    }

    update!(post {
        published_at: laravel::now()
    })
    .await?;

    PostPublished {
        post_id: post.id,
        author_id: post.author_id,
        title: post.title.clone(),
        published_by: me.id,
    }
    .dispatch()
    .await?;

    Ok(())
}
