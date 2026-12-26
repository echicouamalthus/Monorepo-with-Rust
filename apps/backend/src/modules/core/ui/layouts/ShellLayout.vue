<script setup lang="ts">
/**
 * Coque des zones app et admin (04 §3.1) : barre latérale de 72 px (D-094, D-096), topbar,
 * en-tête de page (fil « Module › Onglet », titre, sous-titre, actions), onglets du module
 * ouvert et message de retour en toast. `crumbs` (fiche, création) affiche le fil « Module › Onglet › … ».
 * `tabCounts` ajoute un chiffre aux onglets (« Invitations · 4 »). La recherche Ctrl K, la cloche
 * et la confirmation de déconnexion sont dans `GlobalSearch`, `NotificationsMenu` et `useLogout` ;
 * les entrées sans écran annoncent « Bientôt » (D-116).
 */
import { Head, Link } from '@inertiajs/vue3';
import { computed, onBeforeUnmount, ref, watch } from 'vue';

import ConfirmAction from '../components/ConfirmAction.vue';
import GlobalSearch from '../components/GlobalSearch.vue';
import ImpersonationBanner from '../components/ImpersonationBanner.vue';
import MoreModules from '../components/MoreModules.vue';
import NotificationsMenu from '../components/NotificationsMenu.vue';
import UserMenu from '../components/UserMenu.vue';
import { logoutRequest, useLogout } from '../composables/useLogout';
import { useNavigation } from '../composables/useNavigation';
import { useSaveFailure } from '../composables/useSaveFailure';
import { useShared } from '../composables/useShared';
import { useLocale, useTranslate } from '../composables/useLocale';
import { notice, type Toast, useSoon } from '../composables/useSoon';
import { useTheme } from '../composables/useTheme';
import { BaseIcon, BaseLogo, BaseToast, BaseTooltip, Breadcrumb, LanguageSwitch, PageHeader, TabsBar } from '@app/ui';

const props = defineProps<{
    title: string;
    description?: string;
    crumbs?: { label: string; href?: string }[];
    tabCounts?: { route: string; count: number }[];
}>();
const soon = useSoon();
const logout = useLogout();
useSaveFailure();

const shared = useShared();
const { navigation, current, currentTab, homeActive, othersActive } = useNavigation();
useTheme();
const { locale, locales, setLocale } = useLocale();
const { t, tr } = useTranslate();

// Le fil n'apparaît que sur une sous-page (fiche, création) : la liste a déjà ses onglets (S20).
// Hors barre latérale (Mon profil, S60), la page donne le fil entier.
const trail = computed(() => {
    if (!props.crumbs?.length) return [];
    if (!current.value) return props.crumbs;
    const module = { label: tr(current.value.label), href: current.value.route };
    const tab =
        currentTab.value && current.value.tabs.length > 1 && tr(currentTab.value.label) !== tr(current.value.label)
            ? [{ label: tr(currentTab.value.label), href: currentTab.value.route }]
            : [];
    // Les écrans d'administration commencent par leur zone (« Administration › Utilisateurs › … »).
    const zone = current.value.route.startsWith('/admin') ? [{ label: t('core.shell.administration') }] : [];
    return [...zone, module, ...tab, ...props.crumbs];
});
const tabs = computed(() =>
    current.value && current.value.tabs.length > 1
        ? current.value.tabs.map((tab) => ({
              label: tr(tab.label),
              href: tab.route,
              active: tab.route === currentTab.value?.route,
              soon: tab.soon,
              count: props.tabCounts?.find((entry) => entry.route === tab.route)?.count,
          }))
        : [],
);

const flash = ref<Toast | null>(null);
let timer: ReturnType<typeof setTimeout> | undefined;
function show(toast: Toast | null) {
    flash.value = toast;
    clearTimeout(timer);
    // Un toast avec un lien reste le temps de le lire et de cliquer.
    if (toast) timer = setTimeout(() => (flash.value = null), toast.action ? 12000 : 6000);
}
watch(
    () => shared.value.flash,
    (value) => {
        if (value.status)
            show({ title: tr(value.status), description: value.status_detail ? tr(value.status_detail) : undefined });
        else if (!notice.value) show(null);
    },
    { immediate: true },
);
watch(notice, (value) => {
    if (!value) return;
    show(typeof value === 'string' ? { title: tr(value) } : value);
    notice.value = null;
});

onBeforeUnmount(() => clearTimeout(timer));

function item(active: boolean): string {
    return active ? 'bg-inverse text-on-inverse' : 'text-text-muted hover:text-text-primary';
}
</script>

<template>
    <Head :title="title" />
    <div class="flex min-h-screen bg-bg font-sans text-text-primary">
        <nav
            :aria-label="t('core.shell.main_nav')"
            class="sticky top-0 z-10 flex h-screen w-[72px] shrink-0 flex-col items-center gap-2 py-6"
        >
            <Link href="/" :aria-label="t('core.shell.site')" class="mb-4">
                <BaseLogo />
            </Link>
            <BaseTooltip side="right" :label="t('core.shell.home')">
                <Link
                    :href="navigation.home"
                    :aria-label="t('core.shell.home')"
                    class="flex size-11 items-center justify-center rounded-full transition-colors duration-150"
                    :class="item(homeActive)"
                >
                    <BaseIcon name="layout-grid" />
                </Link>
            </BaseTooltip>
            <span v-if="navigation.bar.length" class="my-2 h-px w-6 bg-border" aria-hidden="true" />
            <BaseTooltip side="right" v-for="entry in navigation.bar" :key="entry.module" :label="tr(entry.label)">
                <button
                    v-if="entry.soon"
                    type="button"
                    :aria-label="tr(entry.label)"
                    class="flex size-11 items-center justify-center rounded-full transition-colors duration-150"
                    :class="item(false)"
                    @click="soon"
                >
                    <BaseIcon :name="entry.icon" />
                </button>
                <Link
                    v-else
                    :href="entry.route"
                    :aria-label="tr(entry.label)"
                    class="flex size-11 items-center justify-center rounded-full transition-colors duration-150"
                    :class="item(entry.module === current?.module)"
                >
                    <BaseIcon :name="entry.icon" />
                </Link>
            </BaseTooltip>
            <div class="mt-auto flex flex-col items-center gap-2">
                <MoreModules
                    v-if="navigation.others.length"
                    :entries="navigation.others"
                    :active="othersActive"
                    :current-module="current?.module"
                />
                <BaseTooltip side="right" :label="t('core.shell.logout')">
                    <button
                        type="button"
                        :aria-label="t('core.shell.logout')"
                        class="flex size-11 items-center justify-center rounded-full text-text-muted transition-colors duration-150 hover:text-text-primary"
                        @click="logout"
                    >
                        <BaseIcon name="log-out" />
                    </button>
                </BaseTooltip>
            </div>
        </nav>

        <div class="pointer-events-none fixed top-20 right-8 z-60">
            <Transition
                enter-active-class="transition duration-200 ease-out"
                enter-from-class="translate-y-2 opacity-0"
                leave-active-class="transition duration-150 ease-in"
                leave-to-class="opacity-0"
            >
                <BaseToast
                    v-if="flash"
                    class="pointer-events-auto"
                    :title="flash.title"
                    :description="flash.description"
                    :action-label="flash.action?.label"
                    :variant="flash.variant"
                    :close-label="t('core.common.close')"
                    @action="flash.action?.run()"
                    @close="flash = null"
                />
            </Transition>
        </div>

        <div class="flex min-w-0 flex-1 flex-col">
            <ImpersonationBanner />
            <header class="sticky top-0 z-20 flex items-center gap-4 bg-bg px-8 py-5">
                <GlobalSearch />
                <span class="flex-1" />
                <LanguageSwitch
                    :model-value="locale"
                    :options="locales"
                    :label="t('core.shell.language')"
                    @update:model-value="setLocale"
                />
                <NotificationsMenu />
                <UserMenu />
            </header>
            <main class="flex-1 px-8 pb-10">
                <!-- Une fiche (S21) pose son propre en-tête et ses onglets à la place de ceux du module. -->
                <template v-if="$slots.header">
                    <Breadcrumb v-if="trail.length" :label="t('core.shell.breadcrumb')" :items="trail" class="mb-4" />
                    <slot name="header" />
                </template>
                <template v-else>
                    <PageHeader :title="title" :subtitle="description">
                        <template v-if="trail.length" #breadcrumb>
                            <Breadcrumb :label="t('core.shell.breadcrumb')" :items="trail" class="mb-1" />
                        </template>
                        <template v-if="$slots.actions" #actions><slot name="actions" /></template>
                    </PageHeader>
                    <TabsBar
                        v-if="tabs.length"
                        :label="t('core.shell.module_tabs')"
                        :tabs="tabs"
                        class="mt-6"
                        @soon="soon"
                    />
                </template>
                <div class="mt-6"><slot /></div>
            </main>
            <ConfirmAction v-model="logoutRequest" />
        </div>
    </div>
</template>
