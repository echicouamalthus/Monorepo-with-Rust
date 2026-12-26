<script setup lang="ts">
/** Carte d'indicateur fantôme (KPI Skeleton, état « Chargement ») : titre, valeur, tendance. */
</script>

<template>
    <div
        class="flex h-[170px] flex-col justify-between rounded-card bg-surface p-6"
        aria-hidden="true"
        data-skeleton
    >
        <span class="h-3 w-36 rounded-pill bg-surface-raised motion-safe:animate-pulse" />
        <span class="h-9 w-[90px] rounded-xl bg-surface-raised motion-safe:animate-pulse" />
        <span class="h-2 w-44 rounded-pill bg-surface-raised motion-safe:animate-pulse" />
    </div>
</template>
