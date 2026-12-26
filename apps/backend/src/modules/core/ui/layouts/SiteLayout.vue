<script setup lang="ts">
/** Gabarit de la zone site (04 §3.3) : en-tête avec le logo, contenu, pied de page. */
import { Head, Link } from '@inertiajs/vue3';
import { computed } from 'vue';

import { BaseLogo, LanguageSwitch } from '@app/ui';

import { useLocale, useTranslate } from '../composables/useLocale';
import { useShared } from '../composables/useShared';
import { useTheme } from '../composables/useTheme';

defineProps<{ title: string }>();

const shared = useShared();
useTheme();
const { locale, locales, setLocale } = useLocale();
const { t } = useTranslate();

const name = computed(() => shared.value.name);
const year = new Date().getFullYear();
</script>

<template>
    <Head :title="title" />
    <div class="flex min-h-screen flex-col bg-bg font-sans text-text-primary">
        <header class="flex items-center justify-between gap-4 px-6 py-8 sm:px-16">
            <Link href="/" class="flex items-center gap-3 text-xl font-semibold">
                <BaseLogo />
                {{ name }}
            </Link>
            <div class="flex items-center gap-4">
                <LanguageSwitch
                    :model-value="locale"
                    :options="locales"
                    :label="t('core.shell.language')"
                    @update:model-value="setLocale"
                />
                <slot name="actions" />
            </div>
        </header>
        <main class="flex flex-1 items-center px-6 sm:px-16">
            <slot />
        </main>
        <footer class="px-6 py-8 text-sm text-text-muted sm:px-16">© {{ year }} {{ name }}</footer>
    </div>
</template>
