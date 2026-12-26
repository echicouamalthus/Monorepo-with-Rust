<script setup lang="ts">
/**
 * Pagination (Molecules/Pagination, Page Button) : rang affiché à gauche, boutons ronds à droite.
 * Les pages viennent du serveur (`PageOf.links`) ; `page: null` est une ellipse. Les boutons restent
 * affichés avec une seule page (‹ et › grisés), comme dans la maquette.
 */
import { Link } from '@inertiajs/vue3';
import { ChevronLeft, ChevronRight } from 'lucide-vue-next';

defineProps<{
    label: string;
    summary: string;
    previousLabel: string;
    nextLabel: string;
    prevUrl: string | null;
    nextUrl: string | null;
    links: { page: number | null; url: string | null; active: boolean }[];
}>();

const button =
    'inline-flex size-9 items-center justify-center rounded-full text-[13px] font-semibold transition-colors duration-150';
</script>

<template>
    <nav :aria-label="label" class="flex flex-wrap items-center justify-between gap-4">
        <span class="text-[13px] text-text-muted">{{ summary }}</span>
        <span v-if="links.length" class="flex items-center gap-1.5">
            <Link
                v-if="prevUrl"
                :href="prevUrl"
                preserve-scroll
                :aria-label="previousLabel"
                :class="[button, 'border border-border text-text-primary hover:bg-surface-raised']"
            >
                <ChevronLeft :size="14" />
            </Link>
            <span v-else :class="[button, 'border border-border opacity-40']" aria-hidden="true">
                <ChevronLeft :size="14" />
            </span>
            <template v-for="(link, index) in links" :key="index">
                <span v-if="link.page === null" :class="[button, 'text-text-muted']" aria-hidden="true">…</span>
                <span v-else-if="link.active" :class="[button, 'bg-inverse text-on-inverse']" aria-current="page">{{
                    link.page
                }}</span>
                <Link
                    v-else
                    :href="link.url ?? ''"
                    preserve-scroll
                    :class="[button, 'border border-border text-text-primary hover:bg-surface-raised']"
                    >{{ link.page }}</Link
                >
            </template>
            <Link
                v-if="nextUrl"
                :href="nextUrl"
                preserve-scroll
                :aria-label="nextLabel"
                :class="[button, 'border border-border text-text-primary hover:bg-surface-raised']"
            >
                <ChevronRight :size="14" />
            </Link>
            <span v-else :class="[button, 'border border-border opacity-40']" aria-hidden="true">
                <ChevronRight :size="14" />
            </span>
        </span>
    </nav>
</template>
