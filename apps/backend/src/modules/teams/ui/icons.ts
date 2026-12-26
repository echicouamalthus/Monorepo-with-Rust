/**
 * La recherche du sélecteur d'icône de M30 et M31 (D-122), lue sur `GET /admin/teams/icons`
 * pendant la saisie : notre serveur interroge Iconify (bibliothèque Lucide) et renvoie des
 * dessins déjà nettoyés. `available` faux : « Recherche indisponible ».
 */
import { computed, ref, watch } from 'vue';

import type { TeamIcon, TeamIconResults } from '@contracts';

/** Moins de lettres : les suggestions, sans appel. */
const MIN_LENGTH = 2;

export function useIconSearch() {
    const term = ref('');
    const results = ref<TeamIcon[]>([]);
    const loading = ref(false);
    const available = ref(true);
    let asked = 0;
    let timer: ReturnType<typeof setTimeout> | undefined;

    const searching = computed(() => term.value.trim().length >= MIN_LENGTH);

    async function load() {
        const ticket = ++asked;
        try {
            const response = await fetch(`/admin/teams/icons?${new URLSearchParams({ q: term.value.trim() })}`, {
                headers: { Accept: 'application/json' },
                credentials: 'same-origin',
            });
            if (ticket !== asked) return;
            const body = response.ok ? ((await response.json()) as TeamIconResults) : null;
            results.value = body?.available ? body.icons : [];
            available.value = body?.available ?? false;
        } catch {
            if (ticket === asked) available.value = false;
        } finally {
            if (ticket === asked) loading.value = false;
        }
    }

    watch(term, () => {
        clearTimeout(timer);
        asked++;
        available.value = true;
        loading.value = searching.value;
        if (searching.value) timer = setTimeout(load, 300);
    });

    /** Repart d'une saisie vide, à l'ouverture de la fenêtre. */
    function reset() {
        clearTimeout(timer);
        term.value = '';
        results.value = [];
        loading.value = false;
        available.value = true;
    }

    return { term, results, loading, available, searching, reset };
}
