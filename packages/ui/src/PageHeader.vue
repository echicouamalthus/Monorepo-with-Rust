<script setup lang="ts">
/**
 * En-tête de page (Molecules/Page Header) : titre 32 px, sous-titre, actions à droite alignées en bas.
 * `#badge` pose une étiquette à côté du titre (« Personnalisé », éditeur de rôle S41).
 */
defineProps<{ title: string; subtitle?: string }>();
</script>

<template>
    <div class="flex flex-wrap items-end justify-between gap-6">
        <div class="flex min-w-0 flex-col gap-1.5">
            <slot name="breadcrumb" />
            <div class="flex flex-wrap items-center gap-3">
                <h1 class="text-[32px] leading-tight font-semibold tracking-[-0.6px]">{{ title }}</h1>
                <slot name="badge" />
            </div>
            <p v-if="subtitle" class="text-sm text-text-muted">{{ subtitle }}</p>
        </div>
        <div v-if="$slots.actions" class="flex items-center gap-2.5"><slot name="actions" /></div>
    </div>
</template>
