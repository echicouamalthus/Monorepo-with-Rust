<script setup lang="ts">
/**
 * Filtre à choix multiple (« Pages/Interactions · Filtre Rôles ») : déclencheur au format d'une
 * liste déroulante, menu de 260 px avec recherche, cases à cocher et nombre par option, puis
 * « Effacer » et « Appliquer · N ». Le choix ne part qu'à l'application ; « Effacer » vide et
 * applique. Les options et tous les textes arrivent en props (D-105, D-107).
 */
import { Check, ChevronDown } from 'lucide-vue-next';
import { CheckboxIndicator, CheckboxRoot, PopoverContent, PopoverPortal, PopoverRoot, PopoverTrigger } from 'reka-ui';
import { computed, ref, watch } from 'vue';

import BaseButton from './BaseButton.vue';
import SearchField from './SearchField.vue';
import { fieldClasses } from './fields';

const props = defineProps<{
    id: string;
    /** Texte du déclencheur (« Tous les rôles », « Comptable », « 2 rôles »). */
    summary: string;
    /** Nom accessible du déclencheur. */
    label: string;
    options: { value: string; label: string; count?: number }[];
    searchPlaceholder: string;
    clearLabel: string;
    applyLabel: string;
    emptyLabel: string;
}>();

const model = defineModel<string[]>({ default: () => [] });

const open = ref(false);
const query = ref('');
const draft = ref<string[]>([]);
watch(open, (value) => {
    if (!value) return;
    draft.value = [...model.value];
    query.value = '';
});

const fold = (text: string) =>
    text
        .normalize('NFD')
        .replace(/\p{Diacritic}/gu, '')
        .toLowerCase();
const visible = computed(() =>
    query.value.trim()
        ? props.options.filter((option) => fold(option.label).includes(fold(query.value.trim())))
        : props.options,
);

function toggle(value: string, checked: boolean | 'indeterminate') {
    draft.value = checked === true ? [...draft.value, value] : draft.value.filter((item) => item !== value);
}

function apply() {
    model.value = props.options.map((option) => option.value).filter((value) => draft.value.includes(value));
    open.value = false;
}

function clear() {
    draft.value = [];
    apply();
}
</script>

<template>
    <PopoverRoot v-model:open="open">
        <PopoverTrigger
            :id="id"
            :aria-label="label"
            :class="[
                fieldClasses,
                'group flex h-11 items-center justify-between gap-2 border-border text-left data-[state=open]:border-text-primary',
            ]"
        >
            <span class="truncate">{{ summary }}</span>
            <ChevronDown
                :size="16"
                class="shrink-0 text-text-muted transition-transform duration-150 group-data-[state=open]:rotate-180"
                aria-hidden="true"
            />
        </PopoverTrigger>
        <PopoverPortal>
            <PopoverContent
                align="start"
                :side-offset="6"
                class="z-60 flex w-[260px] flex-col gap-0.5 rounded-md border border-border bg-surface p-2 shadow-[0_12px_32px_#00000055]"
            >
                <SearchField
                    :id="`${id}-search`"
                    v-model="query"
                    :label="searchPlaceholder"
                    :placeholder="searchPlaceholder"
                    class="mb-1"
                />
                <div class="max-h-[360px] overflow-y-auto">
                    <label
                        v-for="option in visible"
                        :key="option.value"
                        class="flex cursor-pointer items-center gap-2.5 rounded-[8px] px-2.5 py-2 hover:bg-surface-raised"
                    >
                        <CheckboxRoot
                            :model-value="draft.includes(option.value)"
                            class="flex size-5 shrink-0 items-center justify-center rounded-[5px] border-2 border-text-muted transition-colors duration-150 data-[state=checked]:border-accent data-[state=checked]:bg-accent"
                            @update:model-value="toggle(option.value, $event)"
                        >
                            <CheckboxIndicator class="text-on-accent">
                                <Check :size="14" :stroke-width="3" aria-hidden="true" />
                            </CheckboxIndicator>
                        </CheckboxRoot>
                        <span class="flex-1 truncate text-[13px] font-medium text-text-primary">{{
                            option.label
                        }}</span>
                        <span
                            v-if="option.count !== undefined"
                            class="text-xs font-medium text-text-muted tabular-nums"
                            >{{ option.count }}</span
                        >
                    </label>
                    <p v-if="visible.length === 0" class="px-2.5 py-3 text-[13px] text-text-muted">{{ emptyLabel }}</p>
                </div>
                <div class="flex gap-2 px-1 pt-2">
                    <BaseButton variant="ghost" @click="clear">{{ clearLabel }}</BaseButton>
                    <BaseButton icon="check" class="flex-1" @click="apply">
                        {{ draft.length ? `${applyLabel} · ${draft.length}` : applyLabel }}
                    </BaseButton>
                </div>
            </PopoverContent>
        </PopoverPortal>
    </PopoverRoot>
</template>
