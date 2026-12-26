<script setup lang="ts">
/**
 * Bascule de langue (Atoms/Language Switch), dans la barre du haut et la zone site. Les langues
 * viennent du serveur (prop partagée `locales`, D-105). Une langue reste toujours choisie.
 */
import { ToggleGroupItem, ToggleGroupRoot } from 'reka-ui';

import type { Option } from './types';

defineProps<{ label: string; options: Option[] }>();

const model = defineModel<string>({ required: true });

function choose(value: unknown) {
    if (typeof value === 'string' && value) model.value = value;
}
</script>

<template>
    <ToggleGroupRoot
        type="single"
        :model-value="model"
        :aria-label="label"
        class="inline-flex items-center gap-0.5 rounded-pill bg-surface p-1"
        @update:model-value="choose"
    >
        <ToggleGroupItem
            v-for="option in options"
            :key="option.value"
            :value="option.value"
            :lang="option.value"
            class="flex h-7 min-w-8 items-center justify-center rounded-pill px-2 text-xs font-semibold text-text-muted transition-colors duration-150 hover:text-text-primary data-[state=on]:bg-inverse data-[state=on]:text-on-inverse"
        >
            {{ option.label }}
        </ToggleGroupItem>
    </ToggleGroupRoot>
</template>
