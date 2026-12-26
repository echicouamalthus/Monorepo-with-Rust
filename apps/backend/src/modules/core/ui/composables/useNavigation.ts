import { usePage } from '@inertiajs/vue3';
import { computed } from 'vue';

import type { NavEntry, NavLink } from '@contracts';

import { useShared } from './useShared';

/** `/admin/users?page=2` est dans `/admin/users`, pas dans `/admin/user`. */
function within(path: string, route: string): boolean {
    return path === route || path.startsWith(`${route}/`);
}

/** L'onglet le plus précis qui contient `path` (`/admin/blog/tags` plutôt que `/admin/blog`). */
function bestTab(tabs: NavLink[], path: string): NavLink | undefined {
    return tabs.filter((tab) => within(path, tab.route)).sort((a, b) => b.route.length - a.route.length)[0];
}

/**
 * La barre latérale de l'utilisateur (prop partagée `navigation`, D-096) et ce qui est
 * allumé pour la page ouverte : Accueil, un module de la barre, ou ⋯ (module rangé dessous).
 */
export function useNavigation() {
    const page = usePage();
    const shared = useShared();

    const navigation = computed(() => shared.value.navigation);
    const path = computed(() => page.url.split(/[?#]/)[0]);

    const current = computed<NavEntry | undefined>(() => {
        const entries = [...navigation.value.bar, ...navigation.value.others];
        return entries
            .map((entry) => ({ entry, tab: bestTab(entry.tabs, path.value) }))
            .filter((match) => match.tab)
            .sort((a, b) => b.tab!.route.length - a.tab!.route.length)[0]?.entry;
    });

    const currentTab = computed(() => (current.value ? bestTab(current.value.tabs, path.value) : undefined));
    const homeActive = computed(() => path.value === navigation.value.home);
    const othersActive = computed(() =>
        navigation.value.others.some((entry) => entry.module === current.value?.module),
    );

    return { navigation, current, currentTab, homeActive, othersActive };
}
