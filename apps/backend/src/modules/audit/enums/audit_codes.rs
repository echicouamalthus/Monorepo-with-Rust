//! Les codes d'audit écrits par le module `audit` (export du journal) : sa part de la liste fermée
//! (05 §5.1). Le test CA-20 refuse toute entrée dont le code n'est dans aucune liste.

pub const AUDIT_CODES: &[&str] = &["audit.exported"];
