//! Les codes d'audit écrits par le module `blog` (articles et taxonomies, jusqu'au retrait du blog (D-098)) : sa part de la liste fermée
//! (05 §5.1). Le test CA-20 refuse toute entrée dont le code n'est dans aucune liste.

pub const AUDIT_CODES: &[&str] = &[
    "post.created",
    "post.updated",
    "post.published",
    "post.deleted",
    "taxonomy.updated",
];
