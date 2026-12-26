<script setup lang="ts">
/**
 * Champ de recherche (Molecules/Search Field) : pilule surface-raised, loupe, raccourci facultatif.
 * Sans libellé visible : `label` devient le nom accessible.
 */
import { Search } from 'lucide-vue-next';

defineProps<{ id: string; label: string; placeholder?: string; shortcut?: string; name?: string }>();

const model = defineModel<string>({ default: '' });
</script>

<template>
    <label
        :for="id"
        class="flex h-10 w-full items-center gap-2.5 rounded-pill border border-transparent bg-surface-raised py-2 pr-2 pl-4 transition-colors duration-150 focus-within:border-inverse"
    >
        <Search :size="16" class="shrink-0 text-text-muted" aria-hidden="true" />
        <input
            :id="id"
            v-model="model"
            type="search"
            :name="name"
            :placeholder="placeholder"
            :aria-label="label"
            class="min-w-0 flex-1 bg-transparent text-sm text-text-primary placeholder:text-text-muted focus:outline-none"
        />
        <kbd
            v-if="shortcut"
            class="shrink-0 rounded-sm border border-border px-2 py-1 font-sans text-[11px] leading-none font-medium text-text-muted"
            >{{ shortcut }}</kbd
        >
    </label>
</template>
