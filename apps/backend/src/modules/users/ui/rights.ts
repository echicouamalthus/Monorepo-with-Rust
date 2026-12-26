import type { CapabilityLabel } from '@contracts';

import { columnLabel } from './file';

/**
 * « Comptes : voir, modifier · Journal d'audit : voir » : des droits regroupés par ressource de la
 * grille S28, dans l'ordre du catalogue (D-111).
 */
export function rightsSummary(names: string[], labels: CapabilityLabel[], t: (key: string) => string): string {
    const wanted = new Set(names);
    const groups = new Map<string, string[]>();
    for (const label of labels) {
        if (!wanted.has(label.name)) continue;
        const action = label.action === 'other' ? t(label.label) : t(columnLabel[label.action]);
        const resource = t(label.resource);
        groups.set(resource, [...(groups.get(resource) ?? []), action.toLocaleLowerCase()]);
    }
    return [...groups].map(([resource, actions]) => `${resource} : ${actions.join(', ')}`).join(' · ');
}

/** Les ressources touchées, sans les actions (« Comptes et Journal d'audit »). */
export function rightsResources(names: string[], labels: CapabilityLabel[], t: (key: string) => string): string[] {
    const wanted = new Set(names);
    return [...new Set(labels.filter((label) => wanted.has(label.name)).map((label) => t(label.resource)))];
}
