<script setup lang="ts">
/**
 * Bouton (Atoms/Button) : pilule, une seule action primaire par écran. Avec `href`, c'est un
 * lien Inertia ; sans, un `<button>`. Pendant `loading`, il est occupé et ne réagit plus.
 */
import { Link } from '@inertiajs/vue3';
import { LoaderCircle } from 'lucide-vue-next';
import { computed } from 'vue';

import BaseIcon from './BaseIcon.vue';

const props = withDefaults(
    defineProps<{
        variant?: 'primary' | 'secondary' | 'ghost' | 'danger';
        size?: 'sm' | 'md';
        type?: 'button' | 'submit' | 'reset';
        href?: string;
        icon?: string;
        disabled?: boolean;
        loading?: boolean;
    }>(),
    { variant: 'primary', size: 'md', type: 'button' },
);

const variants = {
    primary: 'bg-accent-strong text-on-accent hover:brightness-110',
    secondary: 'bg-surface-raised text-text-primary hover:bg-border',
    ghost: 'border border-border text-text-primary hover:bg-surface-raised',
    danger: 'bg-danger text-on-inverse hover:brightness-110',
};
const sizes = { sm: 'h-8 gap-1.5 px-3 text-xs', md: 'h-10 gap-2 px-4 text-sm' };

const inactive = computed(() => props.disabled || props.loading);
const classes = computed(() => [
    'inline-flex shrink-0 items-center justify-center rounded-pill font-medium whitespace-nowrap transition duration-150 ease-out',
    'disabled:cursor-not-allowed disabled:opacity-50 aria-disabled:pointer-events-none aria-disabled:opacity-50',
    variants[props.variant],
    sizes[props.size],
]);
const iconSize = computed(() => (props.size === 'sm' ? 14 : 16));
</script>

<template>
    <Link v-if="href && !inactive" :href="href" :class="classes">
        <BaseIcon v-if="icon" :name="icon" :size="iconSize" />
        <slot />
    </Link>
    <button v-else :type="type" :class="classes" :disabled="inactive" :aria-busy="loading || undefined">
        <LoaderCircle
            v-if="loading"
            :size="iconSize"
            class="motion-safe:animate-spin"
            aria-hidden="true"
            data-testid="spinner"
        />
        <BaseIcon v-else-if="icon" :name="icon" :size="iconSize" />
        <slot />
    </button>
</template>
