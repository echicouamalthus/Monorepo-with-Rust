//! Messages destinés à l'écran : le serveur n'envoie que des clés (D-036), traduites par le front
//! depuis `packages/i18n`. Une clé porte ses valeurs comme une requête d'URL :
//! `users.invite.sent?count=3`. Les messages de validation, eux, s'écrivent en littéral
//! (`.message("core.validation.max_length?max=:max")`) : Laravel y remplace `:max`.
//! Seuls les e-mails, qui partent sans passer par le front, sont traduits ici ([`translate`]).

use std::sync::OnceLock;

use serde_json::Value;

/// Une clé et ses valeurs, prête pour un flash, une erreur de validation ou un refus.
pub fn message<V: AsRef<str>>(key: &str, params: &[(&str, V)]) -> String {
    if params.is_empty() {
        return key.to_owned();
    }
    let query: Vec<String> = params
        .iter()
        .map(|(name, value)| format!("{name}={}", encode(value.as_ref())))
        .collect();
    format!("{key}?{}", query.join("&"))
}

/// Le texte d'une clé dans la langue du destinataire (`fr` par défaut), ses `{valeurs}`
/// remplacées. Les fichiers sont ceux du front (`packages/i18n`), embarqués à la compilation :
/// une clé absente reste affichée telle quelle, et `scripts/i18n.ts` le signale.
pub fn translate(locale: &str, key: &str, params: &[(&str, &str)]) -> String {
    let text = key
        .split('.')
        .try_fold(catalog(locale), |node, part| node.get(part))
        .and_then(Value::as_str)
        .unwrap_or(key);
    params.iter().fold(text.to_owned(), |text, (name, value)| {
        text.replace(&format!("{{{name}}}"), value)
    })
}

/// Un message du serveur (`clé?nom=valeur`, ou un texte qui n'est pas une clé) traduit comme le
/// ferait le front : pour ce qui part sans passer par lui (export CSV, e-mails).
pub fn translate_message(locale: &str, message: &str) -> String {
    let (key, query) = message.split_once('?').unwrap_or((message, ""));
    if !key.contains('.') || key.contains(' ') {
        return message.to_owned();
    }
    let params: Vec<(String, String)> = query
        .split('&')
        .filter_map(|pair| pair.split_once('='))
        .map(|(name, value)| (name.to_owned(), decode(value)))
        .collect();
    let params: Vec<(&str, &str)> = params
        .iter()
        .map(|(name, value)| (name.as_str(), value.as_str()))
        .collect();
    translate(locale, key, &params)
}

fn decode(value: &str) -> String {
    let bytes = value.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut index = 0;
    while index < bytes.len() {
        match bytes[index] {
            b'%' if index + 2 < bytes.len() => match u8::from_str_radix(&value[index + 1..index + 3], 16) {
                Ok(byte) => {
                    out.push(byte);
                    index += 3;
                }
                Err(_) => {
                    out.push(b'%');
                    index += 1;
                }
            },
            b'+' => {
                out.push(b' ');
                index += 1;
            }
            byte => {
                out.push(byte);
                index += 1;
            }
        }
    }
    String::from_utf8_lossy(&out).into_owned()
}

fn catalog(locale: &str) -> &'static Value {
    static FR: OnceLock<Value> = OnceLock::new();
    static EN: OnceLock<Value> = OnceLock::new();
    let parse = |source: &str| serde_json::from_str(source).unwrap_or(Value::Null);
    match locale {
        "en" => EN.get_or_init(|| parse(include_str!("../../../../../packages/i18n/src/en.json"))),
        _ => FR.get_or_init(|| parse(include_str!("../../../../../packages/i18n/src/fr.json"))),
    }
}

fn encode(value: &str) -> String {
    value
        .bytes()
        .map(|byte| match byte {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => (byte as char).to_string(),
            _ => format!("%{byte:02X}"),
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::{message, translate, translate_message};

    #[test]
    fn a_message_with_values_is_translated_like_the_front_does() {
        let text = translate_message("fr", &message("audit.resource.role", &[("name", "Comptable & co")]));
        assert_eq!(text, "Rôle « Comptable & co »");
        assert_eq!(translate_message("fr", "Awa Mensah"), "Awa Mensah");
    }

    #[test]
    fn a_key_is_translated_with_its_values() {
        assert_eq!(
            translate("fr", "core.validation.max_length", &[("max", "12")]),
            "12 caractères au plus."
        );
        assert_eq!(
            translate("en", "core.validation.required", &[]),
            "This field is required."
        );
        assert_eq!(
            translate("de", "core.validation.required", &[]),
            "Ce champ est obligatoire."
        );
        assert_eq!(translate("fr", "inconnu.cle.absente", &[]), "inconnu.cle.absente");
    }

    #[test]
    fn a_key_without_values_stays_as_is() {
        assert_eq!(message::<&str>("auth.login.failed", &[]), "auth.login.failed");
    }

    #[test]
    fn values_are_encoded_like_a_query_string() {
        assert_eq!(
            message("users.invite.email_taken", &[("name", "Zoé « & = + ?")]),
            "users.invite.email_taken?name=Zo%C3%A9%20%C2%AB%20%26%20%3D%20%2B%20%3F"
        );
        assert_eq!(message("a.b.c", &[("x", "1"), ("y", "2")]), "a.b.c?x=1&y=2");
    }
}
