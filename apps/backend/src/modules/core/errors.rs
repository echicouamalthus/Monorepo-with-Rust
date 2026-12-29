//! Le format d'erreur de l'API (02 §5.9, D-069) et le catalogue ERR (05 §6).
//!
//! Toute réponse d'erreur sous `/api` devient `{"error": {"key", "code", "fields"}}`. La clé est
//! celle que le serveur a donnée (`abort!`, `invalid!`, refus d'une règle), avec ses valeurs en
//! query string (`users.invite.duplicate?email=…`) ; le code ERR sert au support et aux tests.
//! Sans clé, la réponse prend celle du statut (`core.error.not_found`…). Le web garde ses pages et
//! ses erreurs Inertia.

use laravel::http::{Request, Response, StatusCode};
use laravel::prelude::*;
use laravel::validation::InvalidInput;
use serde_json::{Map, Value, json};

/// Une ligne du catalogue : un code, le statut HTTP prévu et les clés qui le portent.
pub struct ErrorCode {
    pub code: &'static str,
    pub status: u16,
    pub keys: &'static [&'static str],
}

/// Le catalogue des erreurs déjà émises par le code. Les autres codes de 05 §6 (SSO, code
/// mobile, paramètres, intégrations…) arrivent avec leur fonctionnalité.
pub const CATALOGUE: &[ErrorCode] = &[
    ErrorCode {
        code: "ERR-001",
        status: 422,
        keys: &["auth.login.failed"],
    },
    ErrorCode {
        code: "ERR-002",
        status: 429,
        keys: &["auth.login.locked", "rbac.access.throttled"],
    },
    ErrorCode {
        code: "ERR-003",
        status: 403,
        keys: &["auth.login.suspended"],
    },
    ErrorCode {
        code: "ERR-004",
        status: 403,
        keys: &["auth.login.not_activated"],
    },
    ErrorCode {
        code: "ERR-005",
        status: 422,
        keys: &["auth.two_factor.invalid_code", "auth.two_factor.invalid_recovery"],
    },
    ErrorCode {
        code: "ERR-006",
        status: 403,
        keys: &["auth.two_factor.required_by_org", "auth.two_factor.required_by_role"],
    },
    ErrorCode {
        code: "ERR-009",
        status: 422,
        keys: &["auth.reset.invalid"],
    },
    ErrorCode {
        code: "ERR-011",
        status: 401,
        keys: &["core.error.unauthenticated"],
    },
    ErrorCode {
        code: "ERR-012",
        status: 422,
        keys: &["auth.password.too_short"],
    },
    ErrorCode {
        code: "ERR-013",
        status: 403,
        keys: &["auth.login.deactivated"],
    },
    ErrorCode {
        code: "ERR-020",
        status: 403,
        keys: &[
            "core.error.forbidden",
            "rbac.role.cannot_manage",
            "teams.team.assign_required",
        ],
    },
    ErrorCode {
        code: "ERR-021",
        status: 409,
        keys: &["users.roles.last_super_admin"],
    },
    ErrorCode {
        code: "ERR-022",
        status: 409,
        keys: &[
            "users.roles.cannot_remove_own_admin",
            "users.two_factor_reset.cannot_self",
        ],
    },
    ErrorCode {
        code: "ERR-023",
        status: 403,
        keys: &[
            "users.impersonation.forbidden",
            "users.impersonation.cannot_self",
            "users.impersonation.cannot_super_admin",
            "users.impersonation.already_active",
        ],
    },
    ErrorCode {
        code: "ERR-030",
        status: 422,
        keys: &["users.invite.email_taken", "users.user.email_taken"],
    },
    ErrorCode {
        code: "ERR-031",
        status: 422,
        keys: &["users.invite.pending"],
    },
    ErrorCode {
        code: "ERR-032",
        status: 410,
        keys: &["users.invitation.closed"],
    },
    ErrorCode {
        code: "ERR-034",
        status: 422,
        keys: &["users.import.too_large", "users.import.too_heavy"],
    },
    ErrorCode {
        code: "ERR-035",
        status: 422,
        keys: &["users.import.bad_format"],
    },
    ErrorCode {
        code: "ERR-038",
        status: 422,
        keys: &["users.profile.manager_self"],
    },
    ErrorCode {
        code: "ERR-039",
        status: 422,
        keys: &["users.profile.phone_taken"],
    },
    ErrorCode {
        code: "ERR-040",
        status: 422,
        keys: &["teams.team.name_taken"],
    },
    ErrorCode {
        code: "ERR-041",
        status: 422,
        keys: &["teams.team.confirmation_mismatch"],
    },
    ErrorCode {
        code: "ERR-042",
        status: 422,
        keys: &["teams.team.lead_required"],
    },
    ErrorCode {
        code: "ERR-050",
        status: 409,
        keys: &["rbac.role.still_assigned"],
    },
    ErrorCode {
        code: "ERR-051",
        status: 422,
        keys: &["rbac.role.unknown_capability", "rbac.access.unknown_capability"],
    },
    ErrorCode {
        code: "ERR-052",
        status: 422,
        keys: &["rbac.role.scope_refused"],
    },
    ErrorCode {
        code: "ERR-053",
        status: 409,
        keys: &["rbac.role.super_locked"],
    },
    ErrorCode {
        code: "ERR-054",
        status: 409,
        keys: &["rbac.role.system_locked", "rbac.role.system_name_locked"],
    },
    ErrorCode {
        code: "ERR-090",
        status: 404,
        keys: &["core.error.not_found"],
    },
    ErrorCode {
        code: "ERR-091",
        status: 422,
        keys: &["core.error.validation"],
    },
    ErrorCode {
        code: "ERR-099",
        status: 500,
        keys: &["core.error.server"],
    },
];

/// Le code ERR d'un message (`clé` ou `clé?valeurs`), s'il est au catalogue.
pub fn code_of(message: &str) -> Option<&'static str> {
    let key = message.split('?').next().unwrap_or_default();
    CATALOGUE
        .iter()
        .find(|entry| entry.keys.contains(&key))
        .map(|entry| entry.code)
}

/// La clé d'un statut sans clé du serveur.
fn status_key(status: StatusCode) -> &'static str {
    match status.as_u16() {
        401 => "core.error.unauthenticated",
        403 => "core.error.forbidden",
        404 => "core.error.not_found",
        405 => "core.error.method_not_allowed",
        419 => "core.error.expired",
        422 => "core.error.validation",
        429 => "core.error.throttled",
        code if code >= 500 => "core.error.server",
        _ => "core.error.request",
    }
}

/// Un message qui a la forme d'une clé de traduction (`a.b.c`, valeurs comprises).
fn is_key(message: &str) -> bool {
    let key = message.split('?').next().unwrap_or_default();
    key.split('.').count() >= 3
        && key.split('.').all(|part| {
            !part.is_empty()
                && part
                    .chars()
                    .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_')
        })
}

/// Le corps `{error: {key, code, fields}}` d'une erreur.
pub fn body(error: &laravel::Error, status: StatusCode) -> Value {
    let mut fields = Map::new();
    let mut key = None;
    if let Some(invalid) = error.downcast_ref::<InvalidInput>() {
        for (field, messages) in invalid.errors() {
            fields.insert(field.clone(), json!(messages));
        }
        // Une seule erreur au catalogue (identifiants faux, lien expiré…) nomme la réponse ;
        // sinon c'est une erreur de validation ordinaire.
        key = invalid
            .errors()
            .values()
            .flatten()
            .find(|message| code_of(message).is_some())
            .cloned();
    } else if !status.is_server_error() {
        key = error.chain().map(ToString::to_string).find(|message| is_key(message));
    }
    let key = key.unwrap_or_else(|| status_key(status).to_owned());
    let code = code_of(&key);
    json!({ "error": { "key": key, "code": code, "fields": fields } })
}

/// Le `respond` du gestionnaire d'erreurs : seules les réponses sous `/api` changent.
pub fn respond(response: Response, error: &laravel::Error, request: &Request) -> Response {
    let path = request.path();
    if path != "/api" && !path.starts_with("/api/") {
        return response;
    }
    let status = response.status();
    let mut rewritten = Response::new((status, Json(body(error, status))));
    for (name, value) in response.headers() {
        if name != "content-type" && name != "content-length" {
            rewritten.headers_mut().insert(name.clone(), value.clone());
        }
    }
    rewritten
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn codes_are_unique_and_keys_belong_to_one_code() {
        let mut codes: Vec<&str> = CATALOGUE.iter().map(|entry| entry.code).collect();
        codes.sort_unstable();
        codes.dedup();
        assert_eq!(codes.len(), CATALOGUE.len());
        let mut keys: Vec<&str> = CATALOGUE.iter().flat_map(|entry| entry.keys.iter().copied()).collect();
        let total = keys.len();
        keys.sort_unstable();
        keys.dedup();
        assert_eq!(keys.len(), total);
        assert!(keys.iter().all(|key| is_key(key)), "{keys:?}");
    }

    #[test]
    fn a_message_with_values_keeps_its_code() {
        assert_eq!(code_of("auth.password.too_short?min=12"), Some("ERR-012"));
        assert_eq!(code_of("users.invite.duplicate?email=a@b.c"), None);
        assert!(is_key("users.invite.duplicate?email=a@b.c"));
        assert!(!is_key("This action is unauthorized."));
        assert!(!is_key("Not Found"));
    }
}
