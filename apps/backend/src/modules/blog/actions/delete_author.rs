use crate::modules::blog::models::Author;

pub async fn handle(author: Author) -> laravel::Result<()> {
    author.delete().await?;
    Ok(())
}
