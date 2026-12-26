/**
 * La grille des rôles (S41, S42) construite depuis le catalogue envoyé par le serveur (D-105) :
 * groupes, ressources, cases par colonne et droits « autres » (rassemblés par module dans la section
 * « Autres droits », chacun gardant la portée de sa ressource). Les portées vont de la plus
 * étroite à la plus large (D-032) ; une ressource n'a qu'une portée pour tous ses droits cochés.
 */
import type { CatalogEntry, GridAction, Permission, Scope } from '@contracts';

export type Granted = Record<string, Scope>;

export type ResourceRow = {
    key: string;
    label: string;
    hint: string;
    object: string;
    /** Le droit de chaque colonne, ou `undefined` quand la colonne n'a pas de droit. */
    cells: (CatalogEntry | undefined)[];
    others: CatalogEntry[];
    entries: CatalogEntry[];
};

/** Un droit hors colonnes, avec la ressource dont il suit la portée. */
export type OtherRight = { row: ResourceRow; entry: CatalogEntry };

export type GroupRows = { label: string; resources: ResourceRow[]; others: OtherRight[]; entries: CatalogEntry[] };

const rank: Record<Scope, number> = { own: 1, team: 2, all: 3 };

export function wider(a: Scope, b: Scope): Scope {
    return rank[a] >= rank[b] ? a : b;
}

/** Les groupes et ressources se suivent dans le catalogue : une clé qui change ouvre une ligne. */
export function groupCatalog(catalog: CatalogEntry[], columns: GridAction[]): GroupRows[] {
    const groups: GroupRows[] = [];
    for (const entry of catalog) {
        let group = groups.at(-1);
        if (!group || group.label !== entry.group) {
            group = { label: entry.group, resources: [], others: [], entries: [] };
            groups.push(group);
        }
        let resource = group.resources.at(-1);
        if (!resource || resource.key !== entry.resource) {
            resource = {
                key: entry.resource,
                label: entry.resource,
                hint: entry.resource_hint,
                object: entry.object,
                cells: columns.map(() => undefined),
                others: [],
                entries: [],
            };
            group.resources.push(resource);
        }
        const column = columns.indexOf(entry.action);
        if (column >= 0 && !resource.cells[column]) resource.cells[column] = entry;
        else {
            resource.others.push(entry);
            group.others.push({ row: resource, entry });
        }
        resource.entries.push(entry);
        group.entries.push(entry);
    }
    return groups;
}

export function toGranted(permissions: Permission[]): Granted {
    return Object.fromEntries(permissions.map((permission) => [permission.capability, permission.scope]));
}

export function toPermissions(granted: Granted, catalog: CatalogEntry[]): Permission[] {
    return catalog
        .filter((entry) => granted[entry.name])
        .map((entry) => ({ capability: entry.name, scope: granted[entry.name] as Scope }));
}

/** La portée d'une ressource : la plus large de ses droits cochés, `null` si aucun. */
export function rowScope(row: ResourceRow, granted: Granted): Scope | null {
    let scope: Scope | null = null;
    for (const entry of row.entries) {
        const mine = granted[entry.name];
        if (mine) scope = scope ? wider(scope, mine) : mine;
    }
    return scope;
}

/** Les portées que tous les droits cochés de la ligne admettent (« Tout » l'est toujours). */
export function admittedScopes(row: ResourceRow, granted: Granted): Scope[] {
    const checked = row.entries.filter((entry) => granted[entry.name]);
    const pool = checked.length ? checked : row.entries;
    const first = pool[0]?.scopes ?? [];
    return first.filter((scope) => pool.every((entry) => entry.scopes.includes(scope)));
}

/** Coche ou décoche `entry` ; toute la ligne reprend une portée admise par ses droits. */
export function toggle(row: ResourceRow, granted: Granted, entry: CatalogEntry, on: boolean): Granted {
    const next = { ...granted };
    const before = rowScope(row, granted);
    if (on) next[entry.name] = before ?? entry.scopes.at(-1) ?? 'all';
    else delete next[entry.name];
    return align(row, next, before);
}

/** Donne `scope` à tous les droits cochés de la ligne. */
export function setRowScope(row: ResourceRow, granted: Granted, scope: Scope): Granted {
    const next = { ...granted };
    for (const entry of row.entries) if (next[entry.name]) next[entry.name] = scope;
    return next;
}

function align(row: ResourceRow, granted: Granted, wanted: Scope | null): Granted {
    const admitted = admittedScopes(row, granted);
    const current = wanted ?? rowScope(row, granted);
    if (!current || !row.entries.some((entry) => granted[entry.name])) return granted;
    const scope = admitted.includes(current) ? current : (admitted.at(-1) ?? 'all');
    return setRowScope(row, granted, scope);
}

/** Coche tout le groupe (module), ou le décoche s'il l'était déjà entièrement. */
export function toggleGroup(group: GroupRows, granted: Granted): Granted {
    const all = group.entries.every((entry) => granted[entry.name]);
    let next = { ...granted };
    for (const row of group.resources) {
        if (all) {
            for (const entry of row.entries) delete next[entry.name];
            continue;
        }
        const scope = rowScope(row, next);
        for (const entry of row.entries) next[entry.name] = scope ?? 'all';
        next = align(row, next, scope ?? 'all');
    }
    return next;
}

export function groupState(group: GroupRows, granted: Granted): boolean | 'indeterminate' {
    const count = group.entries.filter((entry) => granted[entry.name]).length;
    if (count === 0) return false;
    return count === group.entries.length ? true : 'indeterminate';
}

/** Les droits des colonnes d'une ressource (sans ses « autres droits »). */
export function cellEntries(row: ResourceRow): CatalogEntry[] {
    return row.cells.filter((cell): cell is CatalogEntry => Boolean(cell));
}

/** Le nombre de droits dont la présence ou la portée diffère. */
export function changes(before: Granted, after: Granted): number {
    const names = new Set([...Object.keys(before), ...Object.keys(after)]);
    return [...names].filter((name) => before[name] !== after[name]).length;
}

/** M42 « Ajouter » : la portée la plus large l'emporte ; « Remplacer » : la source seule. */
export function merge(target: Granted, source: Granted, replace: boolean): Granted {
    if (replace) return { ...source };
    const next = { ...target };
    for (const [name, scope] of Object.entries(source)) {
        const mine = next[name];
        next[name] = mine ? wider(mine, scope) : scope;
    }
    return next;
}

/** Après une fusion, chaque ligne reprend une seule portée (la plus large admise). */
export function normalize(groups: GroupRows[], granted: Granted): Granted {
    let next = { ...granted };
    for (const group of groups) for (const row of group.resources) next = align(row, next, rowScope(row, next));
    return next;
}

/** L'icône de chaque portée (Molecules/Scope Select) ; « Tout », la plus large, est teintée. */
export const scopeIcon: Record<Scope | 'none', string> = { own: 'user', team: 'users', all: 'globe', none: 'minus' };
