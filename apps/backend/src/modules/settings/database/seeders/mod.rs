use laravel::db::seeder;
use laravel::model::create;

use crate::modules::settings::{ReferenceList, ReferenceValue};

/// (code, libellé FR, libellé EN, actif)
type Value<'a> = (&'a str, &'a str, &'a str, bool);

/// Postes et sites relevés dans la maquette (Paramètres › Référentiels). La maquette ne montre
/// qu'un motif de chaque sorte : les autres sont à confirmer et se modifieront dans Référentiels.
const VALUES: [(ReferenceList, &[Value<'static>]); 4] = [
    (
        ReferenceList::JobTitles,
        &[
            ("DG", "Directrice générale", "Managing director", true),
            (
                "DAF",
                "Directeur administratif et financier",
                "Chief financial officer",
                true,
            ),
            ("ASSIST_DIR", "Assistant·e de direction", "Executive assistant", true),
            ("CHEF_COMPTA", "Chef comptable", "Chief accountant", true),
            ("COMPTABLE", "Comptable", "Accountant", true),
            ("RESP_TECH", "Responsable technique", "Technical lead", true),
            ("DEV", "Développeur·se", "Developer", true),
            ("RESP_COM", "Responsable commercial", "Sales manager", true),
            ("COMMERCIAL", "Commercial·e", "Sales representative", true),
            ("RESP_SUPPORT", "Responsable support", "Support manager", true),
            ("SUPPORT", "Chargé·e de support", "Support agent", true),
            ("RESP_RH", "Responsable RH", "HR manager", true),
            ("CHARGE_RH", "Chargé·e RH", "HR officer", true),
            ("RESP_LOG", "Responsable logistique", "Logistics manager", true),
            ("MAGASINIER", "Magasinier·ère", "Warehouse clerk", true),
            ("STAGIAIRE", "Stagiaire", "Intern", false),
        ],
    ),
    (
        ReferenceList::Sites,
        &[
            ("ABJ_PLATEAU", "Abidjan · Plateau", "Abidjan · Plateau", true),
            ("ABJ_ZONE4", "Abidjan · Zone 4", "Abidjan · Zone 4", true),
            ("SAN_PEDRO", "San-Pédro", "San-Pédro", true),
            ("BOUAKE", "Bouaké", "Bouaké", true),
        ],
    ),
    (
        ReferenceList::SuspensionReasons,
        &[
            ("LONG_ABSENCE", "Absence longue durée", "Long-term absence", true),
            ("UNPAID_LEAVE", "Congé sans solde", "Unpaid leave", true),
            ("INTERNAL_REVIEW", "Enquête interne", "Internal investigation", true),
            ("DISCIPLINARY", "Mesure disciplinaire", "Disciplinary measure", true),
            ("SECURITY", "Compte compromis", "Compromised account", true),
        ],
    ),
    (
        ReferenceList::DepartureReasons,
        &[
            ("VOLUNTARY", "Départ volontaire", "Voluntary departure", true),
            ("END_OF_CONTRACT", "Fin de contrat", "End of contract", true),
            ("DISMISSAL", "Licenciement", "Dismissal", true),
            ("RETIREMENT", "Retraite", "Retirement", true),
        ],
    ),
];

/// Valeurs des listes de référence. Peut être relancé : une valeur existante est gardée.
#[seeder]
pub async fn references_demo() -> laravel::Result<()> {
    for (list, values) in VALUES {
        for (position, (code, label_fr, label_en, active)) in values.iter().enumerate() {
            let position = i32::try_from(position).unwrap_or(i32::MAX);
            ReferenceValue::first_or_create(
                ReferenceValue::list_code.eq(list.code()) & ReferenceValue::code.eq(*code),
                create!(ReferenceValue {
                    list_code: list.code(),
                    code: *code,
                    label_fr: *label_fr,
                    label_en: *label_en,
                    position,
                    active: *active,
                }),
            )
            .await?;
        }
    }
    Ok(())
}
