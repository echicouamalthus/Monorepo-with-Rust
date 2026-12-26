<script setup lang="ts">
/** Étiquette de rôle (Molecules/Role Tag) : pilule bordée ; cadenas pour un rôle système. */
import { Lock } from 'lucide-vue-next';

defineProps<{ locked?: boolean; lockedLabel?: string }>();
</script>

<template>
    <span
        class="inline-flex items-center gap-1.5 rounded-pill border border-border px-3 py-[5px] text-xs leading-none font-semibold whitespace-nowrap text-text-primary"
    >
        <Lock v-if="locked" :size="12" class="text-text-muted" :aria-label="lockedLabel" :aria-hidden="!lockedLabel" />
        <slot />
    </span>
</template>
