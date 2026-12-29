//! Les codes d'audit écrits par le module `teams` (équipes et membres) : sa part de la liste fermée
//! (05 §5.1). Le test CA-20 refuse toute entrée dont le code n'est dans aucune liste.

pub const AUDIT_CODES: &[&str] = &[
    "team.created",
    "team.updated",
    "team.default_role_changed",
    "team.lead_changed",
    "team.member_added",
    "team.member_removed",
    "team.deleted",
];
