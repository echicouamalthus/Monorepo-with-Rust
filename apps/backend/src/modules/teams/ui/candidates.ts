/**
 * Les comptes proposés par M30 (« Ajouter un membre… ») et M32, lus sur
 * `GET /admin/teams/candidates` pendant la saisie. `team` masque ses membres actuels.
 */
import { ref, watch } from 'vue';

import type { TeamCandidate } from '@contracts';

export function useCandidates(team?: () => number | undefined) {
    const term = ref('');
    const results = ref<TeamCandidate[]>([]);
    const loading = ref(false);
    let asked = 0;
    let timer: ReturnType<typeof setTimeout> | undefined;

    async function load() {
        const ticket = ++asked;
        loading.value = true;
        const query = new URLSearchParams({ q: term.value.trim() });
        const id = team?.();
        if (id) query.set('team', String(id));
        try {
            const response = await fetch(`/admin/teams/candidates?${query}`, {
                headers: { Accept: 'application/json' },
                credentials: 'same-origin',
            });
            if (ticket === asked) results.value = response.ok ? ((await response.json()) as TeamCandidate[]) : [];
        } finally {
            if (ticket === asked) loading.value = false;
        }
    }

    watch(term, () => {
        clearTimeout(timer);
        timer = setTimeout(load, 200);
    });

    /** Repart d'une saisie vide (à l'ouverture de la fenêtre) et charge la première page. */
    function reset() {
        term.value = '';
        clearTimeout(timer);
        void load();
    }

    return { term, results, loading, reset };
}
