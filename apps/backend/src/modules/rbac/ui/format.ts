/** Petits formats partagés par les écrans des rôles. */

/** « 15 déc. 2026 » */
export function shortDate(iso: string, locale: string): string {
    return new Intl.DateTimeFormat(locale, { day: 'numeric', month: 'short', year: 'numeric' }).format(new Date(iso));
}

/** « Comptable et Manager », « Comptable, Manager et RH » */
export function listOf(items: string[], locale: string): string {
    return new Intl.ListFormat(locale, { type: 'conjunction' }).format(items);
}
