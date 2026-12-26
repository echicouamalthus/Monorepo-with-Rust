<script setup lang="ts">
/**
 * Gabarit à deux panneaux des pages d'authentification (page 05 de la maquette : S01 à S07,
 * E23) : marque, carte au titre donné, pied avec un lien ou une action et la bascule FR / EN ;
 * panneau rouge à droite sur grand écran. Le contenu de la carte vient du slot. Les toasts
 * demandés par la page (`showToast`, « Bientôt ») s'affichent en haut à droite.
 */
import { Head, Link } from '@inertiajs/vue3';
import { computed, onBeforeUnmount, ref, watch } from 'vue';

import { BaseIcon, BaseLogo, BaseToast, LanguageSwitch } from '@app/ui';

import { useLocale, useTranslate } from '../composables/useLocale';
import { useShared } from '../composables/useShared';
import { notice, type Toast } from '../composables/useSoon';
import { useTheme } from '../composables/useTheme';

defineProps<{
    title: string;
    subtitle?: string;
    panelTitle: string;
    panelLead: string;
    /** Lien du pied (« Retour au site ») ; sans lui, le slot `#footer` prend sa place. */
    backHref?: string;
    backLabel?: string;
}>();

const shared = useShared();
const { theme } = useTheme();
const { locale, locales, setLocale } = useLocale();
const { t, tr } = useTranslate();

const name = computed(() => shared.value.name);
const preview = computed(() => `/images/login-preview-${theme.value === 'light' ? 'light' : 'dark'}.webp`);

const toast = ref<Toast | null>(null);
let timer: ReturnType<typeof setTimeout> | undefined;
watch(notice, (value) => {
    if (!value) return;
    toast.value = typeof value === 'string' ? { title: tr(value) } : value;
    notice.value = null;
    clearTimeout(timer);
    timer = setTimeout(() => (toast.value = null), 6000);
});
onBeforeUnmount(() => clearTimeout(timer));
</script>

<template>
    <Head :title="title" />
    <div class="flex min-h-screen gap-6 bg-bg p-6 font-sans text-text-primary">
        <div class="pointer-events-none fixed top-6 right-6 z-60">
            <Transition
                enter-active-class="transition duration-200 ease-out"
                enter-from-class="translate-y-2 opacity-0"
                leave-active-class="transition duration-150 ease-in"
                leave-to-class="opacity-0"
            >
                <BaseToast
                    v-if="toast"
                    class="pointer-events-auto"
                    :title="toast.title"
                    :description="toast.description"
                    :variant="toast.variant"
                    :close-label="t('core.common.close')"
                    @close="toast = null"
                />
            </Transition>
        </div>
        <main class="flex flex-1 flex-col items-center justify-center gap-7 py-8">
            <Link href="/" class="flex items-center gap-3 text-xl font-bold">
                <BaseLogo />
                {{ name }}
            </Link>

            <div class="flex w-full max-w-[420px] flex-col gap-5 rounded-card bg-surface p-8">
                <div class="flex flex-col gap-2">
                    <h1 class="text-[32px] leading-tight font-semibold tracking-[-0.6px]">{{ title }}</h1>
                    <p v-if="subtitle" class="text-sm leading-normal text-text-muted">{{ subtitle }}</p>
                </div>
                <slot />
            </div>

            <div class="flex w-full max-w-[420px] items-center justify-between gap-4">
                <Link
                    v-if="backHref"
                    :href="backHref"
                    class="inline-flex items-center gap-1.5 text-[13px] font-semibold text-text-muted transition-colors duration-150 hover:text-text-primary"
                >
                    <BaseIcon name="arrow-left" :size="14" />
                    {{ backLabel }}
                </Link>
                <slot v-else name="footer" />
                <LanguageSwitch
                    :model-value="locale"
                    :options="locales"
                    :label="t('core.shell.language')"
                    @update:model-value="setLocale"
                />
            </div>
        </main>

        <aside
            class="hidden w-[640px] shrink-0 flex-col gap-12 overflow-hidden rounded-card bg-accent-strong pt-16 pl-14 text-on-accent lg:flex"
        >
            <div class="flex flex-col gap-4 pr-14">
                <p class="text-5xl leading-[1.1] font-semibold">{{ panelTitle }}</p>
                <p class="text-lg leading-normal">{{ panelLead }}</p>
            </div>
            <div class="relative min-h-0 flex-1">
                <img
                    :src="preview"
                    alt=""
                    class="absolute top-0 left-0 w-[720px] max-w-none rounded-tl-md border-t-[6px] border-l-[6px] border-white/25"
                />
            </div>
        </aside>
    </div>
</template>
