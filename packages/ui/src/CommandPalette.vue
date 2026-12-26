<script setup lang="ts">
/**
 * Palette de recherche (Pages/Interactions · Recherche Ctrl K) : champ, groupes de résultats
 * (Actions, Pages, Utilisateurs…), pied avec les raccourcis. Flèches haut / bas pour choisir,
 * Entrée pour ouvrir, Échap pour fermer. Les groupes et les textes arrivent en props.
 */
import { Search } from 'lucide-vue-next';
import { DialogContent, DialogOverlay, DialogPortal, DialogRoot, DialogTitle, VisuallyHidden } from 'reka-ui';
import { computed, nextTick, ref, watch } from 'vue';

import BaseIcon from './BaseIcon.vue';

export type PaletteItem = { id: string; label: string; hint?: string; icon: string };
export type PaletteGroup = { key: string; label: string; items: PaletteItem[] };

const props = defineProps<{
    groups: PaletteGroup[];
    /** Nom de la boîte et du champ pour les lecteurs d'écran. */
    label: string;
    placeholder?: string;
    /** Le rappel « Échap » à droite du champ. */
    closeHint: string;
    /** Les raccourcis du pied (« ↑↓ naviguer »). */
    hints: string[];
    /** Le texte quand aucun groupe n'a de résultat. */
    emptyLabel: string;
}>();
const open = defineModel<boolean>('open', { default: false });
const query = defineModel<string>('query', { default: '' });
const emit = defineEmits<{ select: [item: PaletteItem] }>();

const flat = computed(() => props.groups.flatMap((group) => group.items));
const active = ref(0);
watch(flat, () => (active.value = 0));
watch(open, (value) => {
    if (value) active.value = 0;
});

const list = ref<HTMLElement | null>(null);
function move(step: number) {
    if (!flat.value.length) return;
    active.value = (active.value + step + flat.value.length) % flat.value.length;
    void nextTick(() =>
        list.value?.querySelector<HTMLElement>(`[data-index="${active.value}"]`)?.scrollIntoView?.({ block: "nearest" }),
    );
}
function choose(index = active.value) {
    const item = flat.value[index];
    if (item) emit('select', item);
}
function indexOf(item: PaletteItem): number {
    return flat.value.indexOf(item);
}
</script>

<template>
    <DialogRoot v-model:open="open">
        <DialogPortal>
            <DialogOverlay class="fixed inset-0 z-40 bg-black/60" />
            <DialogContent
                class="fixed top-[120px] left-1/2 z-50 flex max-h-[calc(100vh-160px)] w-[calc(100%-2rem)] max-w-[640px] -translate-x-1/2 flex-col overflow-hidden rounded-card border border-border bg-surface font-sans text-text-primary shadow-[0_24px_64px_#00000080] focus:outline-none"
            >
                <VisuallyHidden><DialogTitle>{{ label }}</DialogTitle></VisuallyHidden>
                <div class="flex items-center gap-3 border-b border-border px-5 py-4">
                    <Search :size="18" class="shrink-0 text-text-muted" aria-hidden="true" />
                    <input
                        v-model="query"
                        type="text"
                        role="combobox"
                        :aria-label="label"
                        aria-autocomplete="list"
                        aria-controls="command-palette-list"
                        :aria-expanded="true"
                        :aria-activedescendant="flat.length ? `command-palette-${active}` : undefined"
                        :placeholder="placeholder"
                        @keydown.down.prevent="move(1)"
                        @keydown.up.prevent="move(-1)"
                        @keydown.enter.prevent="choose()"
                        class="min-w-0 flex-1 bg-transparent text-[15px] text-text-primary placeholder:text-text-muted focus:outline-none"
                    />
                    <kbd
                        class="shrink-0 rounded-sm bg-surface-raised px-2 py-1 font-sans text-[11px] leading-none font-medium text-text-muted"
                        >{{ closeHint }}</kbd
                    >
                </div>
                <div id="command-palette-list" ref="list" role="listbox" :aria-label="label" class="overflow-y-auto p-2">
                    <p v-if="!flat.length" class="px-3 py-8 text-center text-sm text-text-muted">{{ emptyLabel }}</p>
                    <div v-for="group in groups" v-show="group.items.length" :key="group.key" role="group" class="mb-1">
                        <p class="px-2 pt-2 pb-1.5 text-[11px] font-semibold tracking-wider text-text-muted uppercase">
                            {{ group.label }}
                        </p>
                        <div
                            v-for="item in group.items"
                            :id="`command-palette-${indexOf(item)}`"
                            :key="item.id"
                            role="option"
                            :data-index="indexOf(item)"
                            :aria-selected="indexOf(item) === active"
                            class="flex cursor-pointer items-center gap-3 rounded-md px-3 py-2.5 text-sm"
                            :class="indexOf(item) === active ? 'bg-surface-raised' : ''"
                            @mousemove="active = indexOf(item)"
                            @click="choose(indexOf(item))"
                        >
                            <BaseIcon :name="item.icon" :size="16" class="shrink-0" />
                            <span class="min-w-0 flex-1 truncate">{{ item.label }}</span>
                            <span v-if="item.hint" class="shrink-0 text-xs text-text-muted">{{ item.hint }}</span>
                        </div>
                    </div>
                </div>
                <div class="flex items-center gap-4 border-t border-border px-5 py-3 text-[11px] text-text-muted">
                    <span v-for="hint in hints" :key="hint">{{ hint }}</span>
                </div>
            </DialogContent>
        </DialogPortal>
    </DialogRoot>
</template>
