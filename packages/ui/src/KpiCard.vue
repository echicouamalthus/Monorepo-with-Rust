<script setup lang="ts">
/**
 * Carte d'indicateur (KPI Card) : toute la carte mène à la liste détaillée (03 §7). Sans
 * `href` (liste pas encore construite, D-116), c'est un bouton qui émet `select`.
 * Une seule carte `accent` par écran. Elle prend `accent-strong` : sur `accent`, le titre et
 * la tendance (14 px) tomberaient à 3,9:1 (D-070).
 */
import { Link } from '@inertiajs/vue3';
import { ArrowUpRight } from 'lucide-vue-next';

defineProps<{ title: string; value: string; href?: string; trend?: string; accent?: boolean }>();
const emit = defineEmits<{ select: [] }>();
</script>

<template>
    <component
        :is="href ? Link : 'button'"
        :href="href"
        :type="href ? undefined : 'button'"
        @click="href || emit('select')"
        class="group flex w-full text-left h-[170px] flex-col justify-between rounded-card p-6 transition duration-150 ease-out"
        :class="accent ? 'bg-accent-strong text-on-accent hover:brightness-110' : 'bg-surface hover:bg-surface-raised'"
    >
        <span class="flex items-start justify-between gap-4">
            <span class="text-sm font-medium">{{ title }}</span>
            <span
                class="flex size-10 shrink-0 items-center justify-center rounded-full transition-transform duration-150 group-hover:-translate-y-0.5"
                :class="accent ? 'bg-on-inverse text-inverse' : 'border border-border'"
                aria-hidden="true"
            >
                <ArrowUpRight :size="16" />
            </span>
        </span>
        <span class="flex items-baseline gap-2">
            <span class="text-5xl leading-none font-semibold tabular-nums">{{ value }}</span>
            <span v-if="trend" class="text-xs" :class="accent ? 'text-on-accent' : 'text-text-muted'">{{ trend }}</span>
        </span>
    </component>
</template>
