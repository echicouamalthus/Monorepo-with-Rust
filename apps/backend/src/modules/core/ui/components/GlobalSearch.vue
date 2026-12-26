<script setup lang="ts">
/**
 * Recherche Ctrl K (Pages/Interactions · Recherche Ctrl K) : le champ de la topbar ouvre la
 * palette. Actions et pages viennent de la prop partagée `search`, filtrées ici ; les comptes
 * sont cherchés sur le serveur quand l'utilisateur a le droit de les voir.
 */
import { router } from '@inertiajs/vue3';
import { computed, onBeforeUnmount, onMounted, ref, watch } from 'vue';

import type { PersonHit } from '@contracts';
import { CommandPalette, SearchField, type PaletteGroup, type PaletteItem } from '@app/ui';

import { useTranslate } from '../composables/useLocale';
import { useShared } from '../composables/useShared';
import { useSoon } from '../composables/useSoon';

/** Sans saisie, la palette propose les premières entrées de chaque groupe. */
const SHOWN = 6;

const shared = useShared();
const { t, tr } = useTranslate();
const soon = useSoon();

// statiques: autorisé — les trois raccourcis clavier du pied de la palette sont fixes.
const hints = computed(() => [
    t('core.search.hint_navigate'),
    t('core.search.hint_open'),
    t('core.search.hint_anywhere'),
]);

const open = ref(false);
const query = ref('');
const people = ref<PersonHit[]>([]);

const fold = (value: string) =>
    value
        .normalize('NFD')
        .replace(/\p{Diacritic}/gu, '')
        .toLowerCase();

const entries = computed(() =>
    shared.value.palette.entries.map((entry, index) => ({
        ...entry,
        id: `entry-${index}`,
        label: tr(entry.label),
        hint: tr(entry.hint),
    })),
);
const matching = computed(() => {
    const term = fold(query.value.trim());
    return entries.value.filter((entry) => !term || fold(`${entry.label} ${entry.hint}`).includes(term));
});
const groups = computed<PaletteGroup[]>(() => {
    const item = (entry: (typeof entries.value)[number]): PaletteItem => ({
        id: entry.id,
        label: entry.label,
        hint: entry.hint,
        icon: entry.icon,
    });
    // statiques: autorisé — les trois groupes de la palette (maquette) ; leur contenu vient du serveur.
    return [
        {
            key: 'actions',
            label: t('core.search.actions'),
            items: matching.value
                .filter((entry) => entry.kind === 'action')
                .slice(0, SHOWN)
                .map(item),
        },
        {
            key: 'pages',
            label: t('core.search.pages'),
            items: matching.value
                .filter((entry) => entry.kind === 'page')
                .slice(0, SHOWN)
                .map(item),
        },
        {
            key: 'people',
            label: t('core.search.people'),
            items: people.value.map((person) => ({
                id: `person-${person.id}`,
                label: person.name,
                hint: [tr(person.status_label), person.team].filter(Boolean).join(' · '),
                icon: 'user',
            })),
        },
    ];
});

// Une réponse arrivée après une saisie plus récente est ignorée.
let asked = 0;
let timer: ReturnType<typeof setTimeout> | undefined;
watch(query, (value) => {
    clearTimeout(timer);
    const route = shared.value.palette.people;
    const term = value.trim();
    if (!route || term.length < 2) {
        people.value = [];
        return;
    }
    timer = setTimeout(async () => {
        const ticket = ++asked;
        const response = await fetch(`${route}?q=${encodeURIComponent(term)}`, {
            headers: { Accept: 'application/json' },
            credentials: 'same-origin',
        });
        if (ticket === asked) people.value = response.ok ? ((await response.json()) as PersonHit[]) : [];
    }, 200);
});
watch(open, (value) => {
    if (!value) {
        query.value = '';
        people.value = [];
    }
});

function select(item: PaletteItem) {
    open.value = false;
    const person = people.value.find((candidate) => `person-${candidate.id}` === item.id);
    if (person) return router.visit(person.href);
    const entry = entries.value.find((candidate) => candidate.id === item.id);
    if (!entry) return;
    if (entry.soon) soon();
    else router.visit(entry.route);
}

function onShortcut(event: KeyboardEvent) {
    if ((event.ctrlKey || event.metaKey) && event.key.toLowerCase() === 'k') {
        event.preventDefault();
        open.value = true;
    }
}
function openFrom(event: FocusEvent) {
    (event.target as HTMLElement).blur();
    open.value = true;
}
onMounted(() => document.addEventListener('keydown', onShortcut));
onBeforeUnmount(() => {
    clearTimeout(timer);
    document.removeEventListener('keydown', onShortcut);
});
</script>

<template>
    <div class="w-full max-w-[360px]" role="search">
        <SearchField
            id="global-search"
            :model-value="''"
            :label="t('core.shell.search')"
            :placeholder="t('core.shell.search')"
            shortcut="Ctrl K"
            @focusin="openFrom"
        />
        <CommandPalette
            v-model:open="open"
            v-model:query="query"
            :groups="groups"
            :label="t('core.shell.search')"
            :placeholder="t('core.search.placeholder')"
            :close-hint="t('core.search.escape')"
            :hints="hints"
            :empty-label="t('core.search.empty')"
            @select="select"
        />
    </div>
</template>
