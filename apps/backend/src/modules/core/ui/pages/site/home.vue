<script setup lang="ts">
/** `GET /` : la vitrine (zone site, S00). Un connecté y trouve le lien vers son espace (D-097). */
import { Link } from '@inertiajs/vue3';
import { computed } from 'vue';

import type { PropsOf } from '@contracts';

import { useTranslate } from '../../composables/useLocale';
import { useShared } from '../../composables/useShared';
import SiteLayout from '../../layouts/SiteLayout.vue';
import { BaseIcon } from '@app/ui';

const props = defineProps<PropsOf<'core/site/home'>>();

const shared = useShared();
const name = computed(() => shared.value.name);
const { t } = useTranslate();
const cta = computed(() =>
    props.space
        ? { href: props.space, label: t('core.site.open_space'), icon: 'layout-grid' }
        : { href: '/login', label: t('core.site.login'), icon: 'log-in' },
);
</script>

<template>
    <SiteLayout :title="name">
        <template #actions>
            <Link
                :href="cta.href"
                class="inline-flex items-center gap-2 rounded-pill bg-accent-strong px-5 py-2.5 text-sm font-medium text-on-accent"
            >
                <BaseIcon :name="cta.icon" :size="16" />
                {{ cta.label }}
            </Link>
        </template>

        <div class="grid w-full gap-12 py-12 lg:grid-cols-2 lg:items-center">
            <section>
                <p class="text-xs font-semibold tracking-[0.2em] text-accent-text uppercase">
                    {{ t('core.site.eyebrow') }}
                </p>
                <h1 class="mt-6 text-5xl leading-[1.1] font-semibold sm:text-6xl">
                    {{ t('core.site.title', { name }) }}
                </h1>
                <p class="mt-6 max-w-xl text-lg text-text-muted">
                    {{ t('core.site.lead') }}
                </p>
                <div class="mt-8 flex flex-wrap items-center gap-4">
                    <Link
                        :href="cta.href"
                        class="inline-flex items-center rounded-pill bg-accent-strong px-5 py-2.5 text-sm font-medium text-on-accent"
                    >
                        {{ cta.label }}
                    </Link>
                    <p v-if="!space" class="text-sm text-text-muted">
                        {{ t('core.site.no_account') }}
                    </p>
                </div>
            </section>
            <ul class="flex flex-col gap-4">
                <li
                    v-for="feature in features"
                    :key="feature.title"
                    class="flex items-center gap-4 rounded-card bg-surface p-5"
                >
                    <span
                        class="flex size-11 shrink-0 items-center justify-center rounded-full bg-accent-soft text-accent-text"
                    >
                        <BaseIcon :name="feature.icon" />
                    </span>
                    <span>
                        <span class="block font-medium">{{ t(feature.title) }}</span>
                        <span class="block text-sm text-text-muted">{{ t(feature.text) }}</span>
                    </span>
                </li>
            </ul>
        </div>
    </SiteLayout>
</template>
