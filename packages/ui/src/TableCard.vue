<script setup lang="ts">
/**
 * Carte de liste (Organisms/Users Table) : surface, rayon 24, filtres en tête, tableau, pied.
 * Le tableau va dans le slot par défaut ; les classes de cellules sont dans `table.ts`.
 */
</script>

<template>
    <section class="flex flex-col gap-4 rounded-card bg-surface p-6">
        <div v-if="$slots.filters" class="flex flex-wrap items-center gap-2.5"><slot name="filters" /></div>
        <div class="overflow-x-auto"><slot /></div>
        <slot name="footer" />
    </section>
</template>
