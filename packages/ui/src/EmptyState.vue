<script setup lang="ts">
/** État vide (Molecules/Empty State) : pastille ronde, titre, explication, action facultative en slot. */
import BaseIcon from './BaseIcon.vue';

withDefaults(defineProps<{ title: string; description?: string; icon?: string }>(), { icon: 'search-x' });
</script>

<template>
    <div class="mx-auto flex w-full max-w-[420px] flex-col items-center gap-3 px-6 py-8 text-center">
        <span class="flex size-14 items-center justify-center rounded-full bg-surface-raised text-text-muted">
            <BaseIcon :name="icon" :size="24" />
        </span>
        <p class="text-lg font-semibold text-text-primary">{{ title }}</p>
        <p v-if="description" class="text-[13px] leading-[1.4] text-text-muted">{{ description }}</p>
        <slot />
    </div>
</template>
