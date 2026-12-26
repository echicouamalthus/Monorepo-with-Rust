//! Les appareils connectés d'un compte et la façon de les nommer (S21, S23).

use crate::modules::auth::{ApiToken, SessionRecord, User};
use crate::modules::users::contracts::DeviceSession;
use crate::modules::users::mockup;

pub use crate::modules::core::devices::device_label;

/// Sessions web (la plus récente d'abord), puis appareils mobiles. La table des sessions ne
/// garde pas leur ouverture : la plus récente date de la dernière connexion.
pub async fn of(user: &User, current_session: Option<&str>) -> laravel::Result<Vec<DeviceSession>> {
    let sessions = SessionRecord::query()
        .filter(SessionRecord::user_id.eq(user.id))
        .order_by(SessionRecord::last_activity.desc())
        .get()
        .await?;
    let tokens = ApiToken::query()
        .filter(ApiToken::user_id.eq(user.id))
        .order_by(ApiToken::created_at.desc())
        .get()
        .await?;

    let web = sessions.into_iter().enumerate().map(|(index, session)| DeviceSession {
        current: current_session == Some(session.id.as_str()),
        device: device_label(session.user_agent.as_deref()),
        city: mockup::city_of(session.ip_address.as_deref()).map(str::to_owned),
        ip_address: session.ip_address,
        opened_at: if index == 0 { user.last_login_at } else { None },
        last_active_at: Some(session.last_activity),
        kind: "web".to_owned(),
        id: Some(session.id),
    });
    let mobile = tokens.into_iter().map(|token| DeviceSession {
        id: None,
        kind: "mobile".to_owned(),
        device: token.device.unwrap_or(token.name),
        ip_address: None,
        city: None,
        opened_at: Some(token.created_at),
        last_active_at: token.last_used_at,
        current: false,
    });
    Ok(web.chain(mobile).collect())
}
