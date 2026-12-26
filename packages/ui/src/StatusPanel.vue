<script setup lang="ts">
/**
 * Écran d'état plein cadre (Accès refusé E05, Page introuvable E07) : pastille rouge pâle et son
 * icône, code (« Erreur 403 »), titre, explication, actions en slot et une note facultative.
 */
import BaseIcon from './BaseIcon.vue';

defineProps<{ icon: string; code: string; title: string; description?: string; note?: string }>();
</script>

<template>
    <section class="flex min-h-[calc(100vh-8.5rem)] items-center justify-center rounded-card bg-surface px-6 py-16">
        <div class="flex w-full max-w-[520px] flex-col items-center gap-6 text-center">
            <span class="flex size-[88px] items-center justify-center rounded-[28px] bg-accent-soft text-accent-text">
                <BaseIcon :name="icon" :size="36" />
            </span>
            <p class="text-[13px] font-semibold text-accent-text">{{ code }}</p>
            <h1 class="text-[32px] leading-tight font-semibold text-text-primary">{{ title }}</h1>
            <p v-if="description" class="text-[15px] leading-normal text-text-muted">{{ description }}</p>
            <div v-if="$slots.default" class="flex flex-wrap justify-center gap-3"><slot /></div>
            <p v-if="note" class="text-xs text-text-muted">{{ note }}</p>
        </div>
    </section>
</template>
