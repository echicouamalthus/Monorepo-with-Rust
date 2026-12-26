<script setup lang="ts">
/**
 * Le sélecteur d'icône de M30 et M31 (D-122) : suggestions du serveur, puis recherche dans
 * Lucide (Iconify) par notre serveur. Quatre états maquettés : résultats, chargement, aucun
 * résultat, recherche indisponible (les suggestions restent alors cliquables).
 */
import { computed } from 'vue';

import type { TeamIcon } from '@contracts';
import { BaseIcon, BaseSvg, SearchField } from '@app/ui';

import { useTranslate } from '../../../core/ui/composables/useLocale';
import { useIconSearch } from '../icons';

const props = defineProps<{ suggestions: TeamIcon[]; current?: TeamIcon | null; error?: string }>();
const model = defineModel<string>({ default: '' });

const { t } = useTranslate();
const search = useIconSearch();
defineExpose({ reset: search.reset });

/** Les suggestions, précédées de l'icône actuelle de l'équipe si elle n'en fait pas partie. */
const suggested = computed(() => {
    const current = props.current;
    if (!current || props.suggestions.some((icon) => icon.name === current.name)) return props.suggestions;
    return [current, ...props.suggestions];
});
const showingResults = computed(() => search.searching.value && search.available.value);
const icons = computed(() => (showingResults.value ? search.results.value : suggested.value));
const term = computed(() => search.term.value.trim());

const help = computed(() => {
    if (!search.searching.value) return t('teams.form.icon_hint');
    if (!search.available.value) return t('teams.form.icon_unavailable');
    if (search.loading.value) return t('teams.form.icon_loading');
    if (!search.results.value.length) return t('teams.form.icon_empty_hint');
    return search.results.value.length === 1
        ? t('teams.form.icon_results_one', { term: term.value })
        : t('teams.form.icon_results_many', { count: search.results.value.length, term: term.value });
});

/** Le nom lisible d'une icône : « shopping-cart » pour « lucide:shopping-cart ». */
function label(icon: TeamIcon) {
    return icon.name.split(':').pop() ?? icon.name;
}
</script>

<template>
    <div class="flex flex-col gap-2">
        <div class="flex items-center justify-between">
            <span id="team-icon-label" class="text-[13px] font-semibold">{{ t('teams.form.icon') }}</span>
            <span class="text-xs text-text-muted">{{ t('teams.form.icon_source') }}</span>
        </div>
        <div @keydown.enter.prevent>
            <SearchField
                id="team-icon-search"
                v-model="search.term.value"
                :label="t('teams.form.icon_search')"
                :placeholder="t('teams.form.icon_search')"
            />
        </div>
        <div
            v-if="showingResults && search.loading.value"
            class="grid grid-cols-10 justify-between gap-2"
            :aria-label="t('teams.form.icon_loading')"
        >
            <!-- statiques: autorisé — cases d'attente sans contenu, pas une liste d'options. -->
            <span v-for="index in 20" :key="index" class="size-10 rounded-control bg-surface-raised opacity-50" />
        </div>
        <div
            v-else-if="showingResults && !icons.length"
            class="flex h-[88px] flex-col items-center justify-center gap-1.5 rounded-control border border-border text-[13px] text-text-muted"
        >
            <BaseIcon name="search-x" :size="18" />
            {{ t('teams.form.icon_empty', { term }) }}
        </div>
        <div
            v-else
            class="grid max-h-[88px] grid-cols-10 justify-between gap-2 overflow-y-auto"
            role="radiogroup"
            aria-labelledby="team-icon-label"
        >
            <button
                v-for="icon in icons"
                :key="icon.name"
                type="button"
                role="radio"
                :aria-checked="model === icon.name"
                :aria-label="label(icon)"
                :title="label(icon)"
                class="flex size-10 items-center justify-center rounded-control border transition-colors duration-150"
                :class="
                    model === icon.name
                        ? 'border-accent bg-accent-soft text-accent'
                        : 'border-border bg-surface-raised text-text-primary hover:border-text-muted'
                "
                @click="model = icon.name"
            >
                <BaseSvg :svg="icon.svg" :size="18" />
            </button>
        </div>
        <p
            class="flex items-start gap-1.5 text-xs"
            :class="search.searching.value && !search.available.value ? 'text-warning' : 'text-text-muted'"
        >
            <BaseIcon
                v-if="search.searching.value && !search.available.value"
                name="wifi-off"
                :size="14"
                class="mt-px shrink-0"
            />
            {{ help }}
        </p>
        <p v-if="error" class="text-xs text-danger" role="alert">{{ error }}</p>
    </div>
</template>
