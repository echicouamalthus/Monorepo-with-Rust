<script setup lang="ts">
/**
 * Case à cocher carrée (Atoms/Check) à trois états : décochée, cochée, indéterminée (matrice
 * des permissions). Le libellé est visible ; sans libellé visible, passer `aria-label`.
 * `description` ajoute une ligne d'aide sous le libellé.
 */
import { Check, Minus } from 'lucide-vue-next';
import { CheckboxIndicator, CheckboxRoot } from 'reka-ui';

defineProps<{ id?: string; label?: string; description?: string; name?: string; value?: string; disabled?: boolean }>();

const model = defineModel<boolean | 'indeterminate'>({ default: false });
</script>

<template>
    <label
        class="inline-flex gap-2.5 text-sm text-text-primary"
        :class="[
            disabled ? 'cursor-not-allowed opacity-60' : 'cursor-pointer',
            description ? 'items-start' : 'items-center',
        ]"
    >
        <CheckboxRoot
            :id="id"
            v-model="model"
            :name="name"
            :value="value"
            :disabled="disabled"
            class="flex size-5 shrink-0 items-center justify-center rounded-[5px] border-2 border-text-muted transition-colors duration-150 data-disabled:border-transparent data-disabled:bg-surface-raised data-[state=checked]:border-accent data-[state=checked]:bg-accent data-[state=indeterminate]:border-accent data-[state=indeterminate]:bg-accent"
        >
            <CheckboxIndicator class="text-on-accent">
                <Minus v-if="model === 'indeterminate'" :size="14" :stroke-width="3" aria-hidden="true" />
                <Check v-else :size="14" :stroke-width="3" aria-hidden="true" />
            </CheckboxIndicator>
        </CheckboxRoot>
        <span v-if="description" class="flex flex-col gap-0.5">
            <span>{{ label }}</span>
            <span class="text-xs text-text-muted">{{ description }}</span>
        </span>
        <span v-else-if="label">{{ label }}</span>
    </label>
</template>
