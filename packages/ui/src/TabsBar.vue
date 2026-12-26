<script setup lang="ts">
/**
 * Onglets d'un module (Molecules/Tabs Bar) : liens Inertia, l'actif souligné en accent.
 * Un onglet `soon` (maquetté, sans écran, D-116) est un bouton : la page décide quoi annoncer.
 */
import { Link } from '@inertiajs/vue3';

defineProps<{
    label: string;
    tabs: { label: string; href: string; active: boolean; count?: number; soon?: boolean }[];
}>();
const emit = defineEmits<{ soon: [href: string] }>();

const base = '-mb-px border-b-2 px-0.5 pt-2.5 pb-3 text-sm transition-colors duration-150';
const idle = 'border-transparent font-medium text-text-muted hover:text-text-primary';
</script>

<template>
    <nav :aria-label="label" class="flex gap-6 border-b border-border">
        <template v-for="tab in tabs" :key="tab.href">
            <button v-if="tab.soon" type="button" :class="[base, idle]" @click="emit('soon', tab.href)">
                {{ tab.label }}<template v-if="tab.count !== undefined"> · {{ tab.count }}</template>
            </button>
            <Link
                v-else
                :href="tab.href"
                :class="[base, tab.active ? 'border-accent font-semibold text-text-primary' : idle]"
                :aria-current="tab.active ? 'page' : undefined"
            >
                {{ tab.label }}<template v-if="tab.count !== undefined"> · {{ tab.count }}</template>
            </Link>
        </template>
    </nav>
</template>
