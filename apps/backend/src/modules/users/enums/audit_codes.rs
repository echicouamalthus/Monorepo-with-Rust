//! Les codes d'audit écrits par le module `users` (comptes, invitations, sessions et rôles d'un compte) : sa part de la liste fermée
//! (05 §5.1). Le test CA-20 refuse toute entrée dont le code n'est dans aucune liste.

pub const AUDIT_CODES: &[&str] = &[
    "user.created",
    "user.invited",
    "user.imported",
    "user.updated",
    "user.avatar_updated",
    "user.avatar_removed",
    "user.suspended",
    "user.reactivated",
    "user.suspension_lifted",
    "user.deactivated",
    "user.impersonation_started",
    "user.impersonation_stopped",
    "user.password_reset_sent",
    "user.two_factor_reset",
    "user.sessions_revoked",
    "auth.session_revoked",
    "invitation.resent",
    "invitation.revoked",
    "invitation.accepted",
    "invitation.expired",
    "role.assigned",
    "role.unassigned",
];
