use crate::modules::auth::User;
use crate::modules::auth::contracts::SharedUser;

/// L'utilisateur connecté, tel que le voient toutes les pages (prop partagée `user`) et l'API.
pub fn to_shared(user: &User) -> SharedUser {
    SharedUser {
        id: user.id,
        name: user.name.clone(),
        email: user.email.clone(),
        role: None,
        avatar_url: user.avatar_path.as_ref().map(|path| format!("/storage/{path}")),
        team: None,
    }
}
