use laravel::model::update;

use crate::modules::blog::models::Author;
use crate::modules::blog::validators::UpdateAuthor;

pub async fn handle(author: &mut Author, input: UpdateAuthor) -> laravel::Result<()> {
    update!(author {
        user_id: input.user_id,
        name: &input.name,
        bio: input.bio,
    })
    .await?;
    Ok(())
}
