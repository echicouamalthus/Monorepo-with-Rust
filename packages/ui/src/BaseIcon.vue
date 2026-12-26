<script setup lang="ts">
/** Icône Lucide nommée par une chaîne : le serveur nomme les icônes (navigation, atouts). */
import { computed } from 'vue';

import { iconFor } from './icons';

const props = withDefaults(defineProps<{ name: string; size?: number }>(), { size: 20 });

const component = computed(() => iconFor(props.name));
</script>

<template>
    <component :is="component" :size="size" :stroke-width="1.75" aria-hidden="true" />
</template>
