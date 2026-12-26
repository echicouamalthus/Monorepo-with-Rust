import { router } from '@inertiajs/vue3';
import { computed, watchEffect } from 'vue';

import { useShared } from './useShared';

/**
 * Le thème courant (prop partagée `theme`, lue dans le cookie) et sa bascule.
 * `data-theme` est posé par `app.html` au premier rendu, puis tenu à jour ici.
 */
export function useTheme() {
    const shared = useShared();
    // La page d'erreur peut arriver sans props partagées : sombre par défaut (D-037).
    const theme = computed(() => shared.value.theme ?? 'dark');

    watchEffect(() => {
        document.documentElement.dataset.theme = theme.value;
    });

    function setTheme(next: string) {
        document.documentElement.dataset.theme = next;
        router.put('/preferences/theme', { theme: next }, { preserveScroll: true, preserveState: true });
    }

    return { theme, setTheme };
}
