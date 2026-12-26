import type { GridAction, ReferenceOption } from '@contracts';

/** Le libellé d'une valeur de référentiel dans la langue de l'interface (FR par défaut). */
export function referenceLabel(option: ReferenceOption, locale: string): string {
    return locale === 'en' ? option.label_en : option.label_fr;
}

/** En-têtes des colonnes de la grille S28 ; l'ordre vient du serveur (D-111). */
export const columnLabel: Record<GridAction, string> = {
    view: 'users.grid_column.view',
    create: 'users.grid_column.create',
    update: 'users.grid_column.update',
    delete: 'users.grid_column.delete',
    export: 'users.grid_column.export',
    approve: 'users.grid_column.approve',
    other: 'users.grid_column.other',
};

/** Portée d'une ressource (« Ses données », « Son équipe », « Tout », « Aucune »). */
export const scopeLabel: Record<string, string> = {
    own: 'users.scope.own',
    team: 'users.scope.team',
    all: 'users.scope.all',
    none: 'users.scope.none',
};

/** Icône de la pilule de portée (Molecules/Scope Select). */
export const scopeIcon: Record<string, string> = { own: 'user', team: 'users', all: 'globe', none: 'minus' };

/** L'icône d'une ligne d'activité selon son genre (envoyé par le serveur). */
export const activityIcon: Record<string, string> = {
    login: 'log-in',
    security: 'shield-check',
    account: 'user-pen',
    role: 'shield-plus',
};

/** « mars 2025 », « 18/12/2026 », « 18 déc. 2026 à 09:12 ». */
export function monthYear(value: string, locale: string): string {
    return new Date(value).toLocaleDateString(locale, { month: 'long', year: 'numeric' });
}

export function shortDate(value: string, locale: string): string {
    return new Date(value).toLocaleDateString(locale, { day: '2-digit', month: '2-digit', year: 'numeric' });
}

/** « 3 mars 2025 ». */
export function longDate(value: string, locale: string): string {
    return new Date(value).toLocaleDateString(locale, { day: 'numeric', month: 'long', year: 'numeric' });
}

/** « 08:31 ». */
export function timeOf(value: string, locale: string): string {
    return new Date(value).toLocaleTimeString(locale, { hour: '2-digit', minute: '2-digit' });
}

/** « +225 07 08 09 10 11 » : indicatif puis chiffres par deux ; un autre format reste tel quel. */
export function spacedPhone(phone: string): string {
    const match = /^(\+\d{3})(\d{10})$/.exec(phone.replace(/\s/g, ''));
    return match ? [match[1], ...(match[2].match(/\d{2}/g) ?? [])].join(' ') : phone;
}

export function dateTime(value: string, locale: string): string {
    return new Date(value).toLocaleString(locale, { dateStyle: 'medium', timeStyle: 'short' });
}
