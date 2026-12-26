<script setup lang="ts">
/**
 * `GET /app` : l'accueil de la zone app (S09, maquette « Accueil · En tant qu'Ibrahim Sow »).
 * Raccourcis et tâches viennent de la maquette jusqu'aux modules métier (D-116) : un clic
 * annonce « Bientôt ».
 */
import { computed } from 'vue';

import type { PropsOf } from '@contracts';
import { BaseButton, BaseIcon } from '@app/ui';

import { useLocale, useTranslate } from '../composables/useLocale';
import { useShared } from '../composables/useShared';
import { useSoon } from '../composables/useSoon';
import ShellLayout from '../layouts/ShellLayout.vue';

defineProps<PropsOf<'core/home'>>();

const { t, tr } = useTranslate();
const { locale } = useLocale();
const shared = useShared();
const soon = useSoon();

const firstName = computed(() => shared.value.user?.name.split(' ')[0] ?? '');
const subtitle = computed(() => {
    const today = new Intl.DateTimeFormat(locale.value, { dateStyle: 'full' }).format(new Date());
    const parts = [today.charAt(0).toUpperCase() + today.slice(1), shared.value.name];
    const team = shared.value.user?.team;
    if (team) parts.push(t('core.home.team', { team }));
    return parts.join(' · ');
});
const tones: Record<string, string> = {
    danger: 'text-accent-text',
    warning: 'text-warning',
    muted: 'text-text-muted',
};
</script>

<template>
    <ShellLayout :title="t('core.home.hello', { name: firstName })" :description="subtitle">
        <div class="grid items-start gap-4 lg:grid-cols-2">
            <section class="flex flex-col rounded-card bg-surface px-6 py-5">
                <h2 class="border-b border-border pb-3 text-lg font-semibold">{{ t('core.home.shortcuts_title') }}</h2>
                <button
                    v-for="shortcut in shortcuts"
                    :key="shortcut.title"
                    type="button"
                    class="flex items-center gap-3 border-b border-border py-4 text-left last:border-b-0"
                    @click="soon()"
                >
                    <span
                        class="flex size-10 shrink-0 items-center justify-center rounded-full bg-accent-soft text-accent-text"
                    >
                        <BaseIcon :name="shortcut.icon" :size="18" />
                    </span>
                    <span class="flex min-w-0 flex-1 flex-col">
                        <span class="text-[15px] font-semibold">{{ t(shortcut.title) }}</span>
                        <span class="text-xs text-text-muted">{{ t(shortcut.text) }}</span>
                    </span>
                    <BaseIcon name="chevron-right" :size="18" class="text-text-muted" />
                </button>
            </section>

            <section class="flex flex-col rounded-card bg-surface px-6 py-5">
                <div class="flex items-center justify-between gap-4 border-b border-border pb-3">
                    <h2 class="text-lg font-semibold">{{ t('core.home.tasks_title', { count: tasks.length }) }}</h2>
                    <BaseButton variant="secondary" icon="arrow-right" @click="soon()">{{
                        t('core.home.see_all')
                    }}</BaseButton>
                </div>
                <button
                    v-for="task in tasks"
                    :key="task.title"
                    type="button"
                    class="flex items-center gap-3 border-b border-border py-4 text-left last:border-b-0"
                    @click="soon()"
                >
                    <BaseIcon name="circle" :size="18" class="shrink-0 text-text-muted" />
                    <span class="flex min-w-0 flex-col">
                        <span class="text-sm font-semibold">{{ task.title }}</span>
                        <span class="text-xs" :class="tones[task.tone] ?? tones.muted">{{ tr(task.due) }}</span>
                    </span>
                </button>
            </section>
        </div>
    </ShellLayout>
</template>
