<script setup lang="ts">
/**
 * Pastille de statut (Status Badge, User Status, Role Tag). Le libellé porte toujours
 * l'information, la couleur ne fait que la doubler (04 §7). `accent` : sélection seulement.
 */
import BaseIcon from './BaseIcon.vue';

withDefaults(
    defineProps<{
        variant?: 'neutral' | 'success' | 'warning' | 'danger' | 'accent';
        dot?: boolean;
        icon?: string;
    }>(),
    { variant: 'neutral' },
);

const variants = {
    neutral: 'bg-surface-raised text-text-primary',
    success: 'bg-success-soft text-success',
    warning: 'bg-warning-soft text-warning',
    danger: 'bg-danger-soft text-danger',
    accent: 'bg-accent-strong text-on-accent',
};
const dots = {
    neutral: 'bg-text-muted',
    success: 'bg-success',
    warning: 'bg-warning',
    danger: 'bg-danger',
    accent: 'bg-on-accent',
};
</script>

<template>
    <span
        class="inline-flex items-center gap-1.5 rounded-pill px-2.5 py-1 text-xs leading-none font-medium whitespace-nowrap"
        :class="variants[variant]"
    >
        <span v-if="dot" class="size-1.5 rounded-full" :class="dots[variant]" aria-hidden="true" />
        <BaseIcon v-else-if="icon" :name="icon" :size="12" />
        <slot />
    </span>
</template>
