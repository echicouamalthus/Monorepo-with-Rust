//! Les codes d'audit écrits par le module `auth` (connexion, mot de passe, 2FA et jetons) : sa part de la liste fermée
//! (05 §5.1). Le test CA-20 refuse toute entrée dont le code n'est dans aucune liste.

pub const AUDIT_CODES: &[&str] = &[
    "auth.login",
    "auth.login_failed",
    "auth.logout",
    "auth.token_revoked",
    "auth.recovery_code_used",
    "user.password_changed",
    "user.password_reset",
    "user.password_reset_requested",
    "user.two_factor_enabled",
    "user.two_factor_disabled",
    "user.recovery_codes_regenerated",
];
