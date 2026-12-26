<script setup lang="ts">
/**
 * Choix unique dans une liste courte (Atoms/Radio) ; les options viennent du serveur (D-105).
 * Une option peut porter une explication sous son libellé (S25, M23). `hideLabel` garde le
 * libellé pour les lecteurs d'écran seulement (S26) ; `cards` fait de chaque option une rangée
 * arrondie, teintée quand elle est choisie (M29 « Attribuer un rôle »).
 */
import { RadioGroupIndicator, RadioGroupItem, RadioGroupRoot } from 'reka-ui';

import type { Option } from './types';

withDefaults(
    defineProps<{
        id: string;
        label: string;
        options: Option[];
        name?: string;
        disabled?: boolean;
        orientation?: 'vertical' | 'horizontal';
        hideLabel?: boolean;
        cards?: boolean;
    }>(),
    { orientation: 'vertical' },
);

const model = defineModel<string>();
</script>

<template>
    <RadioGroupRoot
        v-model="model"
        :name="name"
        :disabled="disabled"
        :orientation="orientation"
        :aria-labelledby="`${id}-label`"
        class="flex flex-col gap-3"
    >
        <span
            :id="`${id}-label`"
            class="text-[13px] font-semibold text-text-primary"
            :class="hideLabel ? 'sr-only' : ''"
            >{{ label }}</span
        >
        <div
            :class="
                orientation === 'horizontal'
                    ? 'flex flex-wrap gap-5'
                    : cards
                      ? 'flex flex-col gap-0.5'
                      : 'flex flex-col gap-3'
            "
        >
            <label
                v-for="option in options"
                :key="option.value"
                class="inline-flex text-sm text-text-primary has-data-disabled:cursor-not-allowed has-data-disabled:opacity-60"
                :class="[
                    option.description ? 'items-start' : 'items-center',
                    cards
                        ? 'cursor-pointer gap-3 rounded-xl px-3 py-2 transition-colors duration-150 hover:bg-surface-raised has-data-[state=checked]:bg-accent-soft'
                        : 'gap-2.5',
                ]"
            >
                <RadioGroupItem
                    :value="option.value"
                    :disabled="option.disabled"
                    class="flex size-5 shrink-0 items-center justify-center rounded-full border-2 border-neutral-strong transition-colors duration-150 data-[state=checked]:border-accent"
                >
                    <RadioGroupIndicator class="size-2.5 rounded-full bg-accent" />
                </RadioGroupItem>
                <span v-if="option.description" class="flex flex-col gap-0.5">
                    <span class="font-semibold">{{ option.label }}</span>
                    <span class="text-xs text-text-muted">{{ option.description }}</span>
                </span>
                <span v-else-if="cards" class="font-semibold">{{ option.label }}</span>
                <template v-else>{{ option.label }}</template>
            </label>
        </div>
    </RadioGroupRoot>
</template>
