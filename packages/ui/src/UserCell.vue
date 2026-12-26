<script setup lang="ts">
/** Cellule utilisateur (Molecules/User Cell) : avatar, nom, email ; `suffix` à côté du nom (« vous »). */
import BaseAvatar from './BaseAvatar.vue';

defineProps<{ name: string; email: string; src?: string | null; suffix?: string }>();
</script>

<template>
    <span class="flex min-w-0 items-center gap-3">
        <BaseAvatar :name="name" :src="src" />
        <span class="flex min-w-0 flex-col gap-0.5">
            <span class="truncate text-sm font-semibold text-text-primary">
                {{ name }}<span v-if="suffix" class="ml-1.5 text-xs font-medium text-text-muted">{{ suffix }}</span>
            </span>
            <span class="truncate text-xs text-text-muted">{{ email }}</span>
        </span>
    </span>
</template>
