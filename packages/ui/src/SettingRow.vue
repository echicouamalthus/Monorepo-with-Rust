<script setup lang="ts">
/**
 * Ligne de réglage (Molecules/Setting Row) : libellé et aide à gauche, contrôle à droite. Le
 * slot reçoit `labelId` et `hintId` pour relier le contrôle (`aria-labelledby`, `aria-describedby`).
 */
defineProps<{ id: string; label: string; hint?: string }>();
</script>

<template>
    <div class="flex items-center justify-between gap-6 border-b border-border py-4 last:border-b-0">
        <div class="flex min-w-0 flex-col gap-1">
            <span :id="`${id}-label`" class="text-sm font-medium text-text-primary">{{ label }}</span>
            <span v-if="hint" :id="`${id}-hint`" class="text-xs text-text-muted">{{ hint }}</span>
        </div>
        <div class="shrink-0">
            <slot :label-id="`${id}-label`" :hint-id="hint ? `${id}-hint` : undefined" />
        </div>
    </div>
</template>
