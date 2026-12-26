import type { WritableComputedRef } from 'vue';
import { computed } from 'vue';

import type { Option } from '@app/ui';

/** Valeur du choix « aucun » : une liste Reka n'accepte pas la chaîne vide. */
const NONE = 'none';

/** Les choix d'une liste déroulante d'identifiants (venus du serveur), précédés de « aucun ». */
export function choiceOptions(noneLabel: string, items: { id: number; label: string }[]): Option[] {
    return [{ value: NONE, label: noneLabel }, ...items.map((item) => ({ value: String(item.id), label: item.label }))];
}

/** Relie une liste déroulante (texte) à un identifiant facultatif du formulaire. */
export function idModel(get: () => number | null, set: (id: number | null) => void): WritableComputedRef<string> {
    return computed({
        get: () => (get() === null ? NONE : String(get())),
        set: (value) => set(value === NONE ? null : Number(value)),
    });
}

/** Comme `choiceOptions`, pour une liste dont les valeurs sont déjà du texte (langue, fuseau). */
export function textChoiceOptions(noneLabel: string, items: Option[]): Option[] {
    return [{ value: NONE, label: noneLabel }, ...items];
}

/** Relie une liste déroulante à un texte facultatif du formulaire. */
export function textModel(get: () => string | null, set: (value: string | null) => void): WritableComputedRef<string> {
    return computed({
        get: () => get() ?? NONE,
        set: (value) => set(value === NONE ? null : value),
    });
}
