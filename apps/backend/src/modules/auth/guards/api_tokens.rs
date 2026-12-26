use laravel::auth::RequestGuard;
use laravel::container::singleton;
use laravel::context;
use laravel::prelude::*;

use crate::modules::auth::{ApiToken, User};

const TOKEN_ID: &str = "auth.api_token_id";

/// Guard « Bearer token » (aucun cookie, aucune session).
#[singleton]
pub struct ApiTokens;

impl RequestGuard for ApiTokens {
    type User = User;

    async fn user(&self, request: &Request) -> laravel::Result<Option<User>> {
        let Some(plain) = request.bearer_token() else {
            return Ok(None);
        };

        let Some(token) = ApiToken::first_where(ApiToken::token_hash.eq(ApiToken::hash(plain))).await? else {
            return Ok(None);
        };

        ApiToken::query()
            .filter(ApiToken::id.eq(token.id))
            .update()
            .last_used_at(laravel::now())
            .await?;

        // Valeur cachée : elle n'apparaît pas dans les logs. Sert au logout (révoquer CE jeton).
        context::add_hidden(TOKEN_ID, token.id);

        User::find(token.user_id).await
    }
}

/// L'id du jeton Bearer de la requête en cours (vide pour une requête web).
pub fn current_token_id() -> Option<u64> {
    context::get_hidden(TOKEN_ID)
}
