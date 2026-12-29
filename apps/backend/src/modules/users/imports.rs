//! S26 : lire un fichier CSV d'utilisateurs (D-057) et vérifier chaque ligne comme un
//! formulaire (SEC-12). L'aperçu et l'import relisent le même fichier : rien n'est gardé entre
//! les deux, les lignes sont revérifiées au moment de créer les comptes.

use std::collections::{HashMap, HashSet};

use laravel::validation::invalid;

use crate::modules::auth::{Role, User};
use crate::modules::core::i18n::message;
use crate::modules::settings::{ReferenceList, ReferenceValue};
use crate::modules::teams::models::Team;
use crate::modules::teams::queries::memberships;
use crate::modules::users::contracts::{ImportColumn, ImportIgnored};

/// Au-delà, le fichier est refusé en bloc (D-057, ERR-034).
pub const MAX_LINES: usize = 1_000;

/// Un champ de S25 que peut remplir une colonne.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
enum Field {
    FirstName,
    LastName,
    /// Une seule colonne « nom » : le nom complet, prénom en tête.
    FullName,
    Email,
    JobTitle,
    Site,
    Teams,
    Roles,
    Phone,
}

impl Field {
    fn from_header(header: &str) -> Option<Self> {
        let header = fold(header).replace(['-', '_', ' '], "");
        Some(match header.as_str() {
            "prenom" | "prenoms" | "firstname" => Self::FirstName,
            "nom" | "nomdefamille" | "lastname" => Self::LastName,
            "nomcomplet" | "name" | "fullname" => Self::FullName,
            "email" | "mail" | "courriel" | "adresseemail" => Self::Email,
            "poste" | "fonction" | "jobtitle" => Self::JobTitle,
            "site" | "sites" => Self::Site,
            "equipe" | "equipes" | "team" | "teams" => Self::Teams,
            "role" | "roles" => Self::Roles,
            "telephone" | "tel" | "mobile" | "phone" => Self::Phone,
            _ => return None,
        })
    }

    /// Clé du champ affiché dans « Colonnes ».
    fn label(self) -> &'static str {
        match self {
            Self::FirstName | Self::LastName | Self::FullName => "users.import.field_name",
            Self::Email => "users.import.field_email",
            Self::JobTitle => "users.import.field_job_title",
            Self::Site => "users.import.field_site",
            Self::Teams => "users.import.field_teams",
            Self::Roles => "users.import.field_roles",
            Self::Phone => "users.import.field_phone",
        }
    }
}

/// Une ligne prête : le compte à inviter ou à créer.
#[derive(Debug, Clone)]
pub struct ImportRow {
    pub first_name: String,
    pub last_name: String,
    pub email: String,
    pub phone: Option<String>,
    pub job_title_id: Option<u64>,
    pub site_id: Option<u64>,
    pub role_ids: Vec<u64>,
    pub team_ids: Vec<u64>,
}

/// Le fichier vérifié : colonnes reconnues, lignes prêtes et lignes ignorées avec leur motif.
#[derive(Debug)]
pub struct CheckedFile {
    pub lines: usize,
    pub columns: Vec<ImportColumn>,
    pub ready: Vec<ImportRow>,
    pub ignored: Vec<ImportIgnored>,
}

/// Lit `bytes` (UTF-8, avec ou sans BOM, séparateur `,` ou `;`) et vérifie chaque ligne.
pub async fn check(bytes: &[u8]) -> laravel::Result<CheckedFile> {
    let Ok(text) = std::str::from_utf8(bytes) else {
        invalid!(file => "users.import.bad_format");
    };
    let records = parse(text.trim_start_matches('\u{feff}'));
    let Some((header, rows)) = records.split_first() else {
        invalid!(file => "users.import.bad_format");
    };
    let fields: Vec<Option<Field>> = header.1.iter().map(|cell| Field::from_header(cell)).collect();
    if !fields.contains(&Some(Field::Email)) {
        invalid!(file => "users.import.bad_format");
    }
    let rows: Vec<&(usize, Vec<String>)> = rows
        .iter()
        .filter(|(_, cells)| cells.iter().any(|cell| !cell.trim().is_empty()))
        .collect();
    if rows.len() > MAX_LINES {
        invalid!(file => message("users.import.too_large", &[("max", MAX_LINES.to_string())]));
    }

    let lookups = Lookups::load().await?;
    let mut seen: HashMap<String, usize> = HashMap::new();
    let mut failing: HashSet<Field> = HashSet::new();
    let mut ready = Vec::new();
    let mut ignored = Vec::new();
    for (line, cells) in rows.iter().map(|row| (row.0, &row.1)) {
        let row = Row { fields: &fields, cells };
        match check_row(&lookups, &row, &mut seen, line).await? {
            Ok(row) => ready.push(row),
            Err((field, reason)) => {
                failing.insert(field);
                ignored.push(ImportIgnored {
                    line: line as u64,
                    reason,
                });
            }
        }
    }

    Ok(CheckedFile {
        lines: rows.len(),
        columns: columns(&header.1, &fields, &failing),
        ready,
        ignored,
    })
}

/// Les colonnes dans l'ordre du fichier ; prénom et nom ne font qu'une ligne (« prenom, nom »).
fn columns(headers: &[String], fields: &[Option<Field>], failing: &HashSet<Field>) -> Vec<ImportColumn> {
    let mut columns: Vec<ImportColumn> = Vec::new();
    let mut name_column: Option<usize> = None;
    for (header, field) in headers.iter().zip(fields) {
        let source = header.trim().to_owned();
        match field {
            Some(Field::FirstName | Field::LastName | Field::FullName) => match name_column {
                Some(index) => columns[index].source = format!("{}, {source}", columns[index].source),
                None => {
                    name_column = Some(columns.len());
                    columns.push(ImportColumn {
                        source,
                        field: Field::FullName.label().to_owned(),
                        ok: true,
                    });
                }
            },
            Some(field) => columns.push(ImportColumn {
                source,
                field: field.label().to_owned(),
                ok: !failing.contains(field),
            }),
            None => columns.push(ImportColumn {
                source,
                field: "users.import.field_ignored".to_owned(),
                ok: false,
            }),
        }
    }
    columns
}

/// Les valeurs auxquelles une ligne doit correspondre, chargées une fois par fichier.
struct Lookups {
    job_titles: Vec<ReferenceValue>,
    sites: Vec<ReferenceValue>,
    roles: Vec<Role>,
    teams: Vec<Team>,
}

impl Lookups {
    async fn load() -> laravel::Result<Self> {
        Ok(Self {
            job_titles: ReferenceValue::active_in(ReferenceList::JobTitles).await?,
            sites: ReferenceValue::active_in(ReferenceList::Sites).await?,
            roles: Role::query().get().await?,
            teams: memberships::active().await?,
        })
    }
}

fn reference_id(values: &[ReferenceValue], wanted: &str) -> Option<u64> {
    let wanted = fold(wanted);
    values
        .iter()
        .find(|value| {
            [&value.code, &value.label_fr, &value.label_en]
                .iter()
                .any(|text| fold(text) == wanted)
        })
        .map(|value| value.id)
}

/// Les valeurs multiples d'une cellule : « Manager | Comptable ».
fn items(cell: &str) -> impl Iterator<Item = &str> {
    cell.split(['|', ';', ','])
        .map(str::trim)
        .filter(|item| !item.is_empty())
}

/// Une ligne du fichier, lue par champ.
struct Row<'a> {
    fields: &'a [Option<Field>],
    cells: &'a [String],
}

impl<'a> Row<'a> {
    fn get(&self, wanted: Field) -> Option<&'a str> {
        self.fields
            .iter()
            .position(|field| *field == Some(wanted))
            .and_then(|index| self.cells.get(index))
            .map(|cell| cell.trim())
            .filter(|cell| !cell.is_empty())
    }
}

type RowCheck = Result<ImportRow, (Field, String)>;

async fn check_row(
    lookups: &Lookups,
    row: &Row<'_>,
    seen: &mut HashMap<String, usize>,
    line: usize,
) -> laravel::Result<RowCheck> {
    let value = |field| row.get(field);
    let reject = |field, key: &str, params: &[(&str, &str)]| Ok(Err((field, message(key, params))));

    let Some(email) = value(Field::Email).map(str::to_lowercase) else {
        return reject(Field::Email, "users.import.reason_email_missing", &[]);
    };
    if !looks_like_email(&email) {
        return reject(Field::Email, "users.import.reason_email_invalid", &[("value", &email)]);
    }
    if let Some(first) = seen.get(&email) {
        return reject(
            Field::Email,
            "users.import.reason_email_duplicate",
            &[("line", &first.to_string())],
        );
    }
    seen.insert(email.clone(), line);
    if User::query().filter(User::email.eq(&email)).exists().await? {
        return reject(Field::Email, "users.import.reason_email_taken", &[]);
    }

    let job_title_id = match value(Field::JobTitle) {
        Some(title) => match reference_id(&lookups.job_titles, title) {
            Some(id) => Some(id),
            None => return reject(Field::JobTitle, "users.import.reason_job_title", &[("value", title)]),
        },
        None => None,
    };
    let site_id = match value(Field::Site) {
        Some(site) => match reference_id(&lookups.sites, site) {
            Some(id) => Some(id),
            None => return reject(Field::Site, "users.import.reason_site", &[("value", site)]),
        },
        None => None,
    };
    let mut team_ids = Vec::new();
    for team in value(Field::Teams).into_iter().flat_map(items) {
        let Some(found) = lookups.teams.iter().find(|known| fold(&known.name) == fold(team)) else {
            return match closest_team(lookups.teams.iter().map(|known| known.name.as_str()), team) {
                Some(hint) => reject(
                    Field::Teams,
                    "users.import.reason_team_hint",
                    &[("value", team), ("hint", hint)],
                ),
                None => reject(Field::Teams, "users.import.reason_team", &[("value", team)]),
            };
        };
        if !team_ids.contains(&found.id) {
            team_ids.push(found.id);
        }
    }
    let mut role_ids = Vec::new();
    for wanted in value(Field::Roles).into_iter().flat_map(items) {
        let Some(role) = lookups
            .roles
            .iter()
            .find(|role| fold(&role.label) == fold(wanted) || fold(&role.name) == fold(wanted))
        else {
            return reject(Field::Roles, "users.import.reason_role", &[("value", wanted)]);
        };
        if !role_ids.contains(&role.id) {
            role_ids.push(role.id);
        }
    }
    let phone = value(Field::Phone)
        .map(|phone| phone.split_whitespace().collect::<String>())
        .filter(|phone| !phone.is_empty());
    if let Some(phone) = &phone {
        if !looks_like_phone(phone) {
            return reject(Field::Phone, "users.import.reason_phone", &[("value", phone)]);
        }
        if User::query().filter(User::phone.eq(phone)).exists().await? {
            return reject(Field::Phone, "users.import.reason_phone_taken", &[("value", phone)]);
        }
    }

    let (first_name, last_name) = match (value(Field::FirstName), value(Field::LastName), value(Field::FullName)) {
        (Some(first), last, _) => (first.to_owned(), last.unwrap_or_default().to_owned()),
        (None, Some(full), _) | (None, None, Some(full)) => split_full_name(full),
        (None, None, None) => crate::modules::users::actions::invite_users::names_from_email(&email),
    };

    Ok(Ok(ImportRow {
        first_name,
        last_name,
        email,
        phone,
        job_title_id,
        site_id,
        role_ids,
        team_ids,
    }))
}

/// « Awa Mensah » → (Awa, Mensah) quand le fichier n'a qu'une colonne de nom.
fn split_full_name(full: &str) -> (String, String) {
    match full.split_once(char::is_whitespace) {
        Some((first, last)) => (first.to_owned(), last.trim().to_owned()),
        None => (full.to_owned(), String::new()),
    }
}

/// La même règle que le champ e-mail de S25, sans dépendre d'un formulaire.
fn looks_like_email(email: &str) -> bool {
    let Some((local, domain)) = email.split_once('@') else {
        return false;
    };
    email.len() <= 255
        && !local.is_empty()
        && !domain.contains('@')
        && domain.contains('.')
        && !domain.starts_with('.')
        && !domain.ends_with('.')
        && !email.chars().any(char::is_whitespace)
}

/// Format international (RG-26), comme S25.
fn looks_like_phone(phone: &str) -> bool {
    let digits = phone.strip_prefix('+').unwrap_or("");
    (8..=19).contains(&digits.len()) && digits.chars().all(|c| c.is_ascii_digit()) && !digits.starts_with('0')
}

/// L'équipe la plus proche d'une saisie inconnue (« Achat » → « Achats ? »), à deux lettres près.
fn closest_team<'a>(names: impl IntoIterator<Item = &'a str>, team: &str) -> Option<&'a str> {
    let team = fold(team);
    names
        .into_iter()
        .map(|name| (name, distance(&fold(name), &team)))
        .filter(|(_, distance)| *distance <= 2)
        .min_by_key(|(_, distance)| *distance)
        .map(|(name, _)| name)
}

fn distance(a: &str, b: &str) -> usize {
    let b: Vec<char> = b.chars().collect();
    let mut previous: Vec<usize> = (0..=b.len()).collect();
    for (i, ca) in a.chars().enumerate() {
        let mut current = vec![i + 1];
        for (j, cb) in b.iter().enumerate() {
            let cost = usize::from(ca != *cb);
            current.push((previous[j] + cost).min(previous[j + 1] + 1).min(current[j] + 1));
        }
        previous = current;
    }
    previous[b.len()]
}

/// Minuscules sans accents : « Équipes » et « equipes » désignent la même colonne.
pub fn fold(text: &str) -> String {
    text.trim()
        .to_lowercase()
        .chars()
        .map(|c| match c {
            'à' | 'á' | 'â' | 'ä' | 'ã' | 'å' => 'a',
            'ç' => 'c',
            'è' | 'é' | 'ê' | 'ë' => 'e',
            'ì' | 'í' | 'î' | 'ï' => 'i',
            'ñ' => 'n',
            'ò' | 'ó' | 'ô' | 'ö' | 'õ' => 'o',
            'ù' | 'ú' | 'û' | 'ü' => 'u',
            'ý' | 'ÿ' => 'y',
            other => other,
        })
        .collect()
}

/// Les enregistrements du fichier et leur numéro de ligne (l'en-tête est la ligne 1). Le
/// séparateur est celui de l'en-tête : `;` (Excel en français) ou `,`.
fn parse(text: &str) -> Vec<(usize, Vec<String>)> {
    let first_line = text.lines().next().unwrap_or_default();
    let delimiter = if first_line.matches(';').count() > first_line.matches(',').count() {
        ';'
    } else {
        ','
    };
    let mut records = Vec::new();
    let mut record = Vec::new();
    let mut cell = String::new();
    let mut quoted = false;
    let mut line = 1;
    let mut start = 1;
    let mut chars = text.chars().peekable();
    while let Some(c) = chars.next() {
        match c {
            '"' if quoted && chars.peek() == Some(&'"') => {
                chars.next();
                cell.push('"');
            }
            '"' if quoted => quoted = false,
            '"' if cell.is_empty() => quoted = true,
            '\n' if quoted => {
                line += 1;
                cell.push(c);
            }
            c if c == delimiter && !quoted => record.push(std::mem::take(&mut cell)),
            '\r' if !quoted => {}
            '\n' => {
                record.push(std::mem::take(&mut cell));
                records.push((start, std::mem::take(&mut record)));
                line += 1;
                start = line;
            }
            c => cell.push(c),
        }
    }
    if !cell.is_empty() || !record.is_empty() {
        record.push(cell);
        records.push((start, record));
    }
    records
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_reads_quotes_semicolons_and_line_numbers() {
        let records = parse("prenom;nom;email\r\n\"Awa\";\"Men;sah\";awa@x.ci\n\"Ko\"\"fi\";Diallo;k@x.ci\n");
        assert_eq!(records.len(), 3);
        assert_eq!(records[1], (2, vec!["Awa".into(), "Men;sah".into(), "awa@x.ci".into()]));
        assert_eq!(records[2].0, 3);
        assert_eq!(records[2].1[0], "Ko\"fi");
    }

    #[test]
    fn headers_are_recognised_without_accents() {
        assert_eq!(Field::from_header(" Équipes "), Some(Field::Teams));
        assert_eq!(Field::from_header("E-mail"), Some(Field::Email));
        assert_eq!(Field::from_header("Prénom"), Some(Field::FirstName));
        assert_eq!(Field::from_header("couleur"), None);
    }

    #[test]
    fn an_unknown_team_suggests_the_closest_one() {
        assert_eq!(closest_team(["Direction", "Finance"], "Financ"), Some("Finance"));
        assert_eq!(closest_team(["Direction", "Finance"], "Marketing"), None);
    }
}
