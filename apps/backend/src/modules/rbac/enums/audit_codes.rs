//! Les codes d'audit écrits par le module `rbac` (rôles et demandes d'accès) : sa part de la liste fermée
//! (05 §5.1). Le test CA-20 refuse toute entrée dont le code n'est dans aucune liste.

pub const AUDIT_CODES: &[&str] = &[
    "role.created",
    "role.duplicated",
    "role.updated",
    "role.deleted",
    "access_request.sent",
    "access_request.granted",
    "access_request.refused",
];
