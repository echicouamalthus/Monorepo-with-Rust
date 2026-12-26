<script setup lang="ts">
/** Fil d'Ariane (Molecules/Breadcrumb) : la dernière étape est la page courante, sans lien. */
import { Link } from '@inertiajs/vue3';
import { ChevronRight } from 'lucide-vue-next';

defineProps<{ label: string; items: { label: string; href?: string }[] }>();
</script>

<template>
    <nav :aria-label="label">
        <ol class="flex flex-wrap items-center gap-2 text-[13px]">
            <li v-for="(item, index) in items" :key="index" class="flex items-center gap-2">
                <ChevronRight v-if="index > 0" :size="14" class="text-neutral-strong" aria-hidden="true" />
                <span v-if="index === items.length - 1" aria-current="page" class="font-semibold text-text-primary">{{
                    item.label
                }}</span>
                <Link
                    v-else-if="item.href"
                    :href="item.href"
                    class="font-medium text-text-muted transition-colors duration-150 hover:text-text-primary"
                    >{{ item.label }}</Link
                >
                <span v-else class="font-medium text-text-muted">{{ item.label }}</span>
            </li>
        </ol>
    </nav>
</template>
