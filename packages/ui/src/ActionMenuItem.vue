<script setup lang="ts">
/** Entrée d'un `ActionMenu` : lien Inertia (`href`) ou action (`select`) ; `danger` en rouge. */
import { Link } from '@inertiajs/vue3';
import { DropdownMenuItem } from 'reka-ui';

import BaseIcon from './BaseIcon.vue';

defineProps<{ icon?: string; href?: string; danger?: boolean }>();
const emit = defineEmits<{ select: [] }>();

const classes =
    'flex cursor-default items-center gap-3 rounded-[10px] px-3 py-2.5 text-sm outline-none select-none data-disabled:opacity-50 data-highlighted:bg-surface-raised';
</script>

<template>
    <DropdownMenuItem v-if="href" as-child>
        <Link :href="href" :class="[classes, danger ? 'text-danger' : 'text-text-primary']">
            <BaseIcon v-if="icon" :name="icon" :size="16" />
            <slot />
        </Link>
    </DropdownMenuItem>
    <DropdownMenuItem v-else :class="[classes, danger ? 'text-danger' : 'text-text-primary']" @select="emit('select')">
        <BaseIcon v-if="icon" :name="icon" :size="16" />
        <slot />
    </DropdownMenuItem>
</template>
