<script setup lang="ts">
/** « Autres modules » (M07) : les modules rangés sous ⋯, dans l'ordre de la barre (D-100). */
import { Link } from '@inertiajs/vue3';
import { onBeforeUnmount, onMounted, ref } from 'vue';

import { useLocale, useTranslate } from '../composables/useLocale';

import type { NavEntry } from '@contracts';
import { BaseIcon, BaseTooltip } from '@app/ui';

const props = defineProps<{ entries: NavEntry[]; active: boolean; currentModule?: string }>();

const open = ref(false);
const root = ref<HTMLElement | null>(null);

const { locale } = useLocale();
const { t, tr } = useTranslate();

function addedOn(date: string): string {
    const formatted = new Intl.DateTimeFormat(locale.value, { dateStyle: 'short', timeZone: 'UTC' }).format(
        new Date(`${date}T00:00:00Z`),
    );
    return t('core.shell.added_on', { date: formatted });
}

function onPointerDown(event: PointerEvent) {
    if (open.value && root.value && !root.value.contains(event.target as Node)) {
        open.value = false;
    }
}

function onKeydown(event: KeyboardEvent) {
    if (event.key === 'Escape') {
        open.value = false;
    }
}

onMounted(() => {
    document.addEventListener('pointerdown', onPointerDown);
    document.addEventListener('keydown', onKeydown);
});
onBeforeUnmount(() => {
    document.removeEventListener('pointerdown', onPointerDown);
    document.removeEventListener('keydown', onKeydown);
});
</script>

<template>
    <div ref="root" class="relative">
        <BaseTooltip side="right" :label="t('core.shell.more_modules')">
            <button
                type="button"
                :aria-label="t('core.shell.more_modules')"
                aria-haspopup="menu"
                :aria-expanded="open"
                class="flex size-11 items-center justify-center rounded-full transition-colors duration-150"
                :class="props.active || open ? 'bg-inverse text-on-inverse' : 'text-text-muted hover:text-text-primary'"
                @click="open = !open"
            >
                <BaseIcon name="circle-ellipsis" />
            </button>
        </BaseTooltip>
        <div
            v-if="open"
            role="menu"
            class="absolute bottom-0 left-full z-40 ml-4 w-64 rounded-md border border-border bg-surface-raised p-2 shadow-lg"
        >
            <p class="px-2 pt-1 pb-2 text-[11px] font-medium tracking-wider text-text-muted uppercase">
                {{ t('core.shell.more_modules') }}
            </p>
            <Link
                v-for="entry in entries"
                :key="entry.module"
                :href="entry.route"
                role="menuitem"
                class="flex items-center gap-3 rounded-sm px-2 py-2"
                :class="entry.module === currentModule ? 'bg-accent-soft' : 'hover:bg-surface'"
                @click="open = false"
            >
                <BaseIcon :name="entry.icon" />
                <span class="flex flex-col">
                    <span class="text-sm">{{ tr(entry.label) }}</span>
                    <span class="text-xs text-text-muted">{{ addedOn(entry.added_on) }}</span>
                </span>
            </Link>
        </div>
    </div>
</template>
