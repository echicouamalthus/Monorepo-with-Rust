use laravel::container::Inject;
use laravel::inertia::Page;
use laravel::prelude::*;

use crate::modules::audit::AuditCapability;
use crate::modules::audit::contracts::{AuditFilterState, AuditFormat, AuditIndexProps, AuditPeriodCount};
use crate::modules::audit::log::AuditLogEntry;
use crate::modules::audit::queries::{self, Filters, Names};
use crate::modules::audit::validators::AuditFilters;
use crate::modules::auth::User;
use crate::modules::auth::authz::user_can;
use crate::modules::core::authz::{Capability, CapabilityCatalog};
use crate::modules::core::contracts::{self, PageOf};

pub(super) async fn ensure_can(me: &User, capability: AuditCapability) -> laravel::Result<()> {
    if !user_can(me, capability.name()).await? {
        laravel::abort!(403, "audit.log.denied");
    }
    Ok(())
}

pub(super) fn filters_of(query: AuditFilters) -> Filters {
    Filters::from_query(query.search, query.actor, query.action, query.period)
}

/// Les formats de M50 : CSV, et PDF annoncé « Bientôt » (D-119).
fn formats() -> Vec<AuditFormat> {
    [
        ("csv", "audit.export.csv", "audit.export.csv_hint", false),
        ("pdf", "audit.export.pdf", "audit.export.pdf_hint", true),
    ]
    .into_iter()
    .map(|(value, label, description, soon)| AuditFormat {
        value: value.to_owned(),
        label: label.to_owned(),
        description: description.to_owned(),
        soon,
    })
    .collect()
}

async fn render(
    me: &User,
    filters: Filters,
    opened: Option<AuditLogEntry>,
    catalog: &CapabilityCatalog,
) -> laravel::Result<Page> {
    let page = queries::page(&filters).await?;
    let mut cited: Vec<&AuditLogEntry> = page.items().iter().collect();
    cited.extend(opened.as_ref());
    let names = Names::of(&cited).await?;
    let rows = page
        .items()
        .iter()
        .map(|entry| queries::row(entry, &names, &filters))
        .collect();
    let can_export = user_can(me, AuditCapability::Export.name()).await?;
    let export_counts = if can_export {
        queries::counts(&filters)
            .await?
            .into_iter()
            .map(|(period, count)| AuditPeriodCount { period, count })
            .collect()
    } else {
        Vec::new()
    };
    Ok(contracts::render(AuditIndexProps {
        entries: PageOf::with_data(&page, rows),
        selected: opened
            .as_ref()
            .map(|entry| queries::detail(entry, &names, catalog, &filters)),
        filters: AuditFilterState {
            search: filters.search.clone(),
            actor: filters.actor.clone(),
            action: filters.action.clone(),
            period: filters.period.clone(),
        },
        actors: queries::actor_options().await?,
        actions: queries::action_options(),
        periods: queries::period_options(),
        retention_months: queries::RETENTION_MONTHS,
        can_export,
        export_counts,
        formats: formats(),
    }))
}

/// `GET /admin/audit` (S50) : le journal filtré, sans détail ouvert.
pub async fn index(
    Authenticated(me): Authenticated<User>,
    catalog: Inject<CapabilityCatalog>,
    Query(query): Query<AuditFilters>,
) -> laravel::Result<Page> {
    ensure_can(&me, AuditCapability::View).await?;
    render(&me, filters_of(query), None, &catalog).await
}

/// `GET /admin/audit/{audit_log_entry}` (S51) : la même page, avec le panneau de l'entrée.
pub async fn show(
    Authenticated(me): Authenticated<User>,
    entry: AuditLogEntry,
    catalog: Inject<CapabilityCatalog>,
    Query(query): Query<AuditFilters>,
) -> laravel::Result<Page> {
    ensure_can(&me, AuditCapability::View).await?;
    render(&me, filters_of(query), Some(entry), &catalog).await
}
