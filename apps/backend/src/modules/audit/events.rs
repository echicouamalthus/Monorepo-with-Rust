//! Comment S50 montre chaque code du journal (05 §5.1) : la phrase (« a modifié le rôle »),
//! l'icône, la couleur de la cible et la famille du filtre « Toutes les actions ». Les clés sont
//! écrites en entier pour que `scripts/i18n.ts` les retrouve.

/// La couleur de la cible dans la ligne : `danger` (échec, refus), `warning` (suspension,
/// désactivation), `neutral` sinon.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tone {
    Neutral,
    Warning,
    Danger,
}

impl Tone {
    pub fn code(self) -> &'static str {
        match self {
            Self::Neutral => "neutral",
            Self::Warning => "warning",
            Self::Danger => "danger",
        }
    }
}

/// Un code du journal tel que l'écran le montre.
pub struct Event {
    /// La phrase qui suit l'acteur (« a modifié le rôle »).
    pub phrase: &'static str,
    /// Le titre du détail S51 (« Rôle modifié »).
    pub title: &'static str,
    pub icon: &'static str,
    pub tone: Tone,
    pub family: &'static str,
}

const fn event(
    phrase: &'static str,
    title: &'static str,
    icon: &'static str,
    tone: Tone,
    family: &'static str,
) -> Event {
    Event {
        phrase,
        title,
        icon,
        tone,
        family,
    }
}

/// Les familles du filtre, dans l'ordre de la liste.
pub const FAMILIES: [(&str, &str); 8] = [
    ("logins", "audit.family.logins"),
    ("accounts", "audit.family.accounts"),
    ("security", "audit.family.security"),
    ("invitations", "audit.family.invitations"),
    ("teams", "audit.family.teams"),
    ("roles", "audit.family.roles"),
    ("access", "audit.family.access"),
    ("audit", "audit.family.audit"),
];

/// Un code inconnu (module retiré, code ajouté sans phrase) garde une phrase neutre.
const OTHER: Event = event(
    "audit.event.other",
    "audit.event.other_title",
    "scroll-text",
    Tone::Neutral,
    "",
);

pub fn of(code: &str) -> Event {
    use Tone::{Danger, Neutral, Warning};
    match code {
        "auth.login" => event(
            "audit.event.login",
            "audit.event.login_title",
            "log-in",
            Neutral,
            "logins",
        ),
        "auth.login_failed" => event(
            "audit.event.login_failed",
            "audit.event.login_failed_title",
            "triangle-alert",
            Danger,
            "logins",
        ),
        "auth.session_revoked" => event(
            "audit.event.session_revoked",
            "audit.event.session_revoked_title",
            "log-out",
            Neutral,
            "logins",
        ),
        "user.sessions_revoked" => event(
            "audit.event.sessions_revoked",
            "audit.event.sessions_revoked_title",
            "log-out",
            Neutral,
            "logins",
        ),
        "auth.recovery_code_used" => event(
            "audit.event.recovery_code_used",
            "audit.event.recovery_code_used_title",
            "key-round",
            Warning,
            "logins",
        ),
        "user.created" => event(
            "audit.event.user_created",
            "audit.event.user_created_title",
            "user-plus",
            Neutral,
            "accounts",
        ),
        "user.imported" => event(
            "audit.event.user_imported",
            "audit.event.user_imported_title",
            "upload",
            Neutral,
            "accounts",
        ),
        "user.updated" => event(
            "audit.event.user_updated",
            "audit.event.user_updated_title",
            "user-pen",
            Neutral,
            "accounts",
        ),
        "user.avatar_updated" => event(
            "audit.event.avatar_updated",
            "audit.event.avatar_updated_title",
            "camera",
            Neutral,
            "accounts",
        ),
        "user.avatar_removed" => event(
            "audit.event.avatar_removed",
            "audit.event.avatar_removed_title",
            "camera",
            Neutral,
            "accounts",
        ),
        "user.suspended" => event(
            "audit.event.suspended",
            "audit.event.suspended_title",
            "ban",
            Warning,
            "accounts",
        ),
        "user.reactivated" => event(
            "audit.event.reactivated",
            "audit.event.reactivated_title",
            "rotate-ccw",
            Neutral,
            "accounts",
        ),
        "user.suspension_lifted" => event(
            "audit.event.suspension_lifted",
            "audit.event.suspension_lifted_title",
            "rotate-ccw",
            Neutral,
            "accounts",
        ),
        "user.deactivated" => event(
            "audit.event.deactivated",
            "audit.event.deactivated_title",
            "user-x",
            Warning,
            "accounts",
        ),
        "user.impersonation_started" => event(
            "audit.event.impersonation_started",
            "audit.event.impersonation_started_title",
            "venetian-mask",
            Warning,
            "accounts",
        ),
        "user.impersonation_stopped" => event(
            "audit.event.impersonation_stopped",
            "audit.event.impersonation_stopped_title",
            "venetian-mask",
            Neutral,
            "accounts",
        ),
        "user.password_changed" => event(
            "audit.event.password_changed",
            "audit.event.password_changed_title",
            "key-round",
            Neutral,
            "security",
        ),
        "user.password_reset" => event(
            "audit.event.password_reset",
            "audit.event.password_reset_title",
            "key-round",
            Neutral,
            "security",
        ),
        "user.password_reset_sent" => event(
            "audit.event.password_reset_sent",
            "audit.event.password_reset_sent_title",
            "mail",
            Neutral,
            "security",
        ),
        "user.password_reset_requested" => event(
            "audit.event.password_reset_requested",
            "audit.event.password_reset_requested_title",
            "mail",
            Neutral,
            "security",
        ),
        "user.two_factor_enabled" => event(
            "audit.event.two_factor_enabled",
            "audit.event.two_factor_enabled_title",
            "shield-check",
            Neutral,
            "security",
        ),
        "user.two_factor_disabled" => event(
            "audit.event.two_factor_disabled",
            "audit.event.two_factor_disabled_title",
            "shield-minus",
            Warning,
            "security",
        ),
        "user.two_factor_reset" => event(
            "audit.event.two_factor_reset",
            "audit.event.two_factor_reset_title",
            "shield-off",
            Warning,
            "security",
        ),
        "user.recovery_codes_regenerated" => event(
            "audit.event.recovery_codes_regenerated",
            "audit.event.recovery_codes_regenerated_title",
            "key-round",
            Neutral,
            "security",
        ),
        "user.invited" => event(
            "audit.event.invited",
            "audit.event.invited_title",
            "user-plus",
            Neutral,
            "invitations",
        ),
        "invitation.resent" => event(
            "audit.event.invitation_resent",
            "audit.event.invitation_resent_title",
            "send",
            Neutral,
            "invitations",
        ),
        "invitation.revoked" => event(
            "audit.event.invitation_revoked",
            "audit.event.invitation_revoked_title",
            "circle-x",
            Warning,
            "invitations",
        ),
        "invitation.accepted" => event(
            "audit.event.invitation_accepted",
            "audit.event.invitation_accepted_title",
            "check",
            Neutral,
            "invitations",
        ),
        "invitation.expired" => event(
            "audit.event.invitation_expired",
            "audit.event.invitation_expired_title",
            "clock-alert",
            Neutral,
            "invitations",
        ),
        "role.created" => event(
            "audit.event.role_created",
            "audit.event.role_created_title",
            "shield-plus",
            Neutral,
            "roles",
        ),
        "role.duplicated" => event(
            "audit.event.role_duplicated",
            "audit.event.role_duplicated_title",
            "copy",
            Neutral,
            "roles",
        ),
        "role.updated" => event(
            "audit.event.role_updated",
            "audit.event.role_updated_title",
            "shield",
            Neutral,
            "roles",
        ),
        "role.deleted" => event(
            "audit.event.role_deleted",
            "audit.event.role_deleted_title",
            "trash-2",
            Danger,
            "roles",
        ),
        "role.assigned" => event(
            "audit.event.role_assigned",
            "audit.event.role_assigned_title",
            "shield-plus",
            Neutral,
            "roles",
        ),
        "role.unassigned" => event(
            "audit.event.role_unassigned",
            "audit.event.role_unassigned_title",
            "shield-minus",
            Neutral,
            "roles",
        ),
        "access_request.sent" => event(
            "audit.event.access_sent",
            "audit.event.access_sent_title",
            "send",
            Neutral,
            "access",
        ),
        "access_request.granted" => event(
            "audit.event.access_granted",
            "audit.event.access_granted_title",
            "check",
            Neutral,
            "access",
        ),
        "team.created" => event(
            "audit.event.team_created",
            "audit.event.team_created_title",
            "users",
            Neutral,
            "teams",
        ),
        "team.updated" => event(
            "audit.event.team_updated",
            "audit.event.team_updated_title",
            "pencil",
            Neutral,
            "teams",
        ),
        "team.default_role_changed" => event(
            "audit.event.team_default_role_changed",
            "audit.event.team_default_role_changed_title",
            "shield-check",
            Neutral,
            "teams",
        ),
        "team.lead_changed" => event(
            "audit.event.team_lead_changed",
            "audit.event.team_lead_changed_title",
            "crown",
            Neutral,
            "teams",
        ),
        "team.member_added" => event(
            "audit.event.team_member_added",
            "audit.event.team_member_added_title",
            "user-plus",
            Neutral,
            "teams",
        ),
        "team.member_removed" => event(
            "audit.event.team_member_removed",
            "audit.event.team_member_removed_title",
            "user-minus",
            Warning,
            "teams",
        ),
        "team.deleted" => event(
            "audit.event.team_deleted",
            "audit.event.team_deleted_title",
            "trash-2",
            Danger,
            "teams",
        ),
        "access_request.refused" => event(
            "audit.event.access_refused",
            "audit.event.access_refused_title",
            "x",
            Danger,
            "access",
        ),
        "audit.exported" => event(
            "audit.event.exported",
            "audit.event.exported_title",
            "download",
            Neutral,
            "audit",
        ),
        _ => OTHER,
    }
}

/// Les codes d'une famille, pour filtrer en base.
pub fn codes_of(family: &str) -> Vec<String> {
    KNOWN
        .iter()
        .filter(|code| of(code).family == family)
        .map(|code| (*code).to_owned())
        .collect()
}

/// Les codes que [`of`] connaît.
const KNOWN: [&str; 46] = [
    "auth.login",
    "auth.login_failed",
    "auth.session_revoked",
    "user.sessions_revoked",
    "auth.recovery_code_used",
    "user.created",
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
    "user.password_changed",
    "user.password_reset",
    "user.password_reset_sent",
    "user.password_reset_requested",
    "user.two_factor_enabled",
    "user.two_factor_disabled",
    "user.two_factor_reset",
    "user.recovery_codes_regenerated",
    "user.invited",
    "invitation.resent",
    "invitation.revoked",
    "invitation.accepted",
    "invitation.expired",
    "team.created",
    "team.updated",
    "team.default_role_changed",
    "team.lead_changed",
    "team.member_added",
    "team.member_removed",
    "team.deleted",
    "role.created",
    "role.duplicated",
    "role.updated",
    "role.deleted",
    "role.assigned",
    "role.unassigned",
    "access_request.sent",
    "access_request.granted",
    "access_request.refused",
    "audit.exported",
];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_known_code_has_a_family_of_the_filter() {
        for code in KNOWN {
            let family = of(code).family;
            assert!(FAMILIES.iter().any(|(value, _)| *value == family), "{code}");
        }
    }
}
