<script setup lang="ts">
/**
 * Un dessin SVG fourni par le serveur, déjà nettoyé par lui (icônes d'équipe venues d'Iconify,
 * D-122) : jamais un texte saisi. Le trait suit celui de `BaseIcon` (1,75).
 */
withDefaults(defineProps<{ svg: string; size?: number }>(), { size: 20 });
</script>

<template>
    <span
        class="inline-flex shrink-0 [&_[stroke-width]]:[stroke-width:1.75] [&>svg]:size-full"
        :style="{ width: `${size}px`, height: `${size}px` }"
        aria-hidden="true"
        v-html="svg"
    />
</template>
