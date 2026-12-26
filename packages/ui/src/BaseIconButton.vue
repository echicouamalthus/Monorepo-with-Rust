<script setup lang="ts">
/**
 * Bouton rond à icône seule (Atoms/Icon Button). `label` est obligatoire : il devient le nom
 * accessible et l'infobulle (04 §7, D-042). Avec `href`, c'est un lien Inertia.
 */
import { Link } from '@inertiajs/vue3';
import { computed } from 'vue';

import BaseIcon from './BaseIcon.vue';
import BaseTooltip from './BaseTooltip.vue';

// La racine est l'infobulle, qui n'affiche aucun élément : `@click` et les autres attributs
// vont sur le bouton lui-même.
defineOptions({ inheritAttrs: false });

const props = withDefaults(
    defineProps<{
        icon: string;
        label: string;
        variant?: 'primary' | 'secondary' | 'ghost' | 'inverse';
        size?: 'sm' | 'md';
        href?: string;
        disabled?: boolean;
        tooltipSide?: 'top' | 'right' | 'bottom' | 'left';
    }>(),
    { variant: 'secondary', size: 'md', tooltipSide: 'top' },
);

const variants = {
    primary: 'bg-accent-strong text-on-accent hover:brightness-110',
    secondary: 'bg-surface-raised text-text-primary hover:bg-border',
    ghost: 'border border-border text-text-primary hover:bg-surface-raised',
    inverse: 'bg-inverse text-on-inverse hover:opacity-90',
};

const classes = computed(() => [
    'inline-flex shrink-0 items-center justify-center rounded-full transition duration-150 ease-out',
    'disabled:cursor-not-allowed disabled:opacity-50',
    variants[props.variant],
    props.size === 'sm' ? 'size-8' : 'size-10',
]);
</script>

<template>
    <BaseTooltip :label="label" :side="tooltipSide">
        <Link v-if="href && !disabled" v-bind="$attrs" :href="href" :aria-label="label" :class="classes">
            <BaseIcon :name="icon" :size="size === 'sm' ? 14 : 16" />
        </Link>
        <button v-else v-bind="$attrs" type="button" :aria-label="label" :class="classes" :disabled="disabled">
            <BaseIcon :name="icon" :size="size === 'sm' ? 14 : 16" />
        </button>
    </BaseTooltip>
</template>
