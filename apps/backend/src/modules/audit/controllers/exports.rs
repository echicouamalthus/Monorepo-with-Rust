use laravel::http::Download;
use laravel::prelude::*;
use laravel::time::Dates;
use serde_json::json;

use super::journal::{ensure_can, filters_of};
use crate::modules::audit::AuditCapability;
use crate::modules::audit::queries::{self, Names};
use crate::modules::audit::validators::AuditFilters;
use crate::modules::auth::User;
use crate::modules::core::audit::Origin;
use crate::modules::core::controllers::preferences::locale_of;
use crate::modules::core::i18n::{translate, translate_message};
use crate::modules::core::settings;

/// Un champ CSV entre guillemets quand il contient le séparateur, un guillemet ou un saut de ligne.
fn field(text: &str) -> String {
    if text.contains([';', '"', '\n', '\r']) {
        format!("\"{}\"", text.replace('"', "\"\""))
    } else {
        text.to_owned()
    }
}

/// `GET /admin/audit/export?…&ip=0|1` (M50) : les lignes de S50 avec les mêmes filtres, période
/// comprise, traduites comme à l'écran (CA-21), en CSV pour Excel (point-virgule, BOM).
/// L'export est lui-même inscrit au journal (D-119).
pub async fn show(
    Authenticated(me): Authenticated<User>,
    Query(query): Query<AuditFilters>,
    request: Request,
) -> laravel::Result<Download> {
    ensure_can(&me, AuditCapability::Export).await?;
    let with_ip = query.ip.as_deref() != Some("0");
    let filters = filters_of(query);
    let entries = queries::all(&filters).await?;
    let refs: Vec<_> = entries.iter().collect();
    let names = Names::of(&refs).await?;
    let locale = locale_of(&request).await?;
    let zone = match me.timezone.clone() {
        Some(zone) => zone,
        None => settings::current().await?.timezone.clone(),
    };
    let t = |key: &str| translate(locale, key, &[]);

    let mut header = vec![
        t("audit.export.column_reference"),
        t("audit.export.column_date"),
        t("audit.export.column_actor"),
        t("audit.export.column_action"),
    ];
    if with_ip {
        header.push(t("audit.export.column_ip"));
    }
    let mut csv = String::from("\u{feff}");
    csv.push_str(&header.iter().map(|cell| field(cell)).collect::<Vec<_>>().join(";"));
    csv.push_str("\r\n");
    for entry in &entries {
        let row = queries::row(entry, &names, &filters);
        let date = match entry.occurred_at.in_tz(&zone) {
            Ok(local) => local.format("%d/%m/%Y %H:%M").to_string(),
            Err(_) => entry.occurred_at.format("%d/%m/%Y %H:%M").to_string(),
        };
        let action = match &row.target {
            Some(target) => format!("{} {target}", translate_message(locale, &row.phrase)),
            None => translate_message(locale, &row.phrase),
        };
        let mut cells = vec![
            queries::reference(entry),
            date,
            translate_message(locale, &row.actor.name),
            action,
        ];
        if with_ip {
            cells.push(row.ip_address.unwrap_or_default());
        }
        csv.push_str(&cells.iter().map(|cell| field(cell)).collect::<Vec<_>>().join(";"));
        csv.push_str("\r\n");
    }

    Origin::from_request(&request, Some(me.id))
        .entry("audit.exported")
        .after(json!({
            "count": entries.len(),
            "period": filters.period,
            "action": filters.action,
            "actor": filters.actor,
            "ip": with_ip,
            "format": "csv",
        }))
        .record()
        .await?;

    let day = laravel::now().timestamp().format("%Y-%m-%d").to_string();
    Ok(Download::new(format!("journal-audit-{day}.csv"), csv))
}
