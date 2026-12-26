<script setup lang="ts">
/**
 * Ligne fantôme (Molecules/Skeleton Row, état « Chargement ») : case, pastille, deux lignes de
 * texte, puis `columns` cellules en pilule ou en trait. Décorative : le conteneur de la liste
 * porte `aria-busy` et annonce le chargement.
 */
withDefaults(defineProps<{ columns?: number; selectable?: boolean }>(), { columns: 4, selectable: false });

const cells = ['h-6 w-28', 'h-2 w-20', 'h-6 w-[72px]', 'h-2 w-28'];
</script>

<template>
    <div class="flex items-center gap-4 border-b border-border px-2 py-4" aria-hidden="true" data-skeleton>
        <span v-if="selectable" class="size-5 shrink-0 rounded-md bg-surface-raised motion-safe:animate-pulse" />
        <span class="size-10 shrink-0 rounded-full bg-surface-raised motion-safe:animate-pulse" />
        <span class="flex min-w-0 flex-1 flex-col gap-2">
            <span class="h-2 w-40 max-w-full rounded-pill bg-surface-raised motion-safe:animate-pulse" />
            <span class="h-2 w-56 max-w-full rounded-pill bg-surface-raised motion-safe:animate-pulse" />
        </span>
        <span
            v-for="n in columns"
            :key="n"
            class="hidden shrink-0 rounded-pill bg-surface-raised motion-safe:animate-pulse md:block"
            :class="cells[(n - 1) % cells.length]"
        />
    </div>
</template>
