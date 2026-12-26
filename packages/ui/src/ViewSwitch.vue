<script setup lang="ts">
/**
 * Bascule grille / liste (Molecules/View Switch). Les vues proposées viennent de la page
 * (D-105) ; chacune a son infobulle. Une vue reste toujours choisie.
 */
import { ToggleGroupItem, ToggleGroupRoot } from 'reka-ui';

import BaseIcon from './BaseIcon.vue';
import BaseTooltip from './BaseTooltip.vue';
import type { IconOption } from './types';

defineProps<{ label: string; options: IconOption[] }>();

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
        class="inline-flex items-center gap-1 rounded-pill bg-surface p-1"
        @update:model-value="choose"
    >
        <BaseTooltip v-for="option in options" :key="option.value" :label="option.label">
            <ToggleGroupItem
                :value="option.value"
                :aria-label="option.label"
                class="flex size-8 items-center justify-center rounded-full text-text-muted transition-colors duration-150 hover:text-text-primary data-[state=on]:bg-inverse data-[state=on]:text-on-inverse"
            >
                <BaseIcon :name="option.icon" :size="16" />
            </ToggleGroupItem>
        </BaseTooltip>
    </ToggleGroupRoot>
</template>
