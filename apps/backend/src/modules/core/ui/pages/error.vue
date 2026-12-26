<script setup lang="ts">
/**
 * Page d'erreur (`HandleInertiaRequests::error_page`). Connecté : dans la coque, l'écran d'état de
 * la maquette (E05 « Accès refusé » avec la permission manquante, E07 « Page introuvable »).
 * Invité : le même panneau seul. Un refus qui porte une clé (`blog.post.own_only`, D-036)
 * l'affiche. « Demander l'accès » ouvre M06 ; une fois envoyée, le bouton devient « Demande
 * envoyée » et la référence s'affiche (E06, D-120).
 */
import { Head, usePage } from '@inertiajs/vue3';
import { computed, ref } from 'vue';

import type { PropsOf } from '@contracts';
import { BaseButton, StatusPanel } from '@app/ui';

import { useLocale, useTranslate } from '../composables/useLocale';
import { useShared } from '../composables/useShared';
import { useTheme } from '../composables/useTheme';
import RequestAccessDialog from '../components/RequestAccessDialog.vue';
import ShellLayout from '../layouts/ShellLayout.vue';

const props = defineProps<PropsOf<'core/error'>>();
useTheme();
useLocale();
const { t, tr } = useTranslate();
const shared = useShared();
const page = usePage();
const requesting = ref(false);
/** La référence de la demande envoyée (E06), gardée après le passage du flash. */
const sentReference = ref<string | null>(null);

const status = computed(() => props.error.status);
const signedIn = computed(() => Boolean(shared.value.user));
const home = computed(() => (signedIn.value ? shared.value.navigation?.home || '/' : '/'));
const denied = computed(() => (status.value === 403 ? (shared.value.denied ?? null) : null));
/** Un message du serveur qui est une clé traduite (refus métier) ; sinon `null`. */
const keyed = computed(() => {
    const translated = tr(props.error.message);
    return translated !== props.error.message ? translated : null;
});

const icon = computed(() => {
    if (status.value === 403) return 'lock-keyhole';
    if (status.value === 404) return 'map-pin-off';
    return 'triangle-alert';
});
const title = computed(() => {
    if (denied.value) return t(denied.value.title);
    if (status.value === 403) return t('core.error.forbidden_title');
    if (status.value === 404) return t('core.error.not_found_title');
    if (status.value === 419) return t('core.error.expired_title');
    return t('core.error.server_title');
});
const description = computed(() => {
    if (keyed.value) return keyed.value;
    if (denied.value) {
        const { resource, permission, roles } = denied.value;
        const parts = [t('core.denied.permission', { permission: `${t(resource)} · ${t(permission)}` })];
        if (roles.length === 0) parts.push(t('core.denied.no_role'));
        else if (roles.length === 1) parts.push(t('core.denied.roles_one', { roles: roles[0] }));
        else parts.push(t('core.denied.roles', { roles: roles.join(', ') }));
        parts.push(t('core.denied.grant'));
        return parts.join(' ');
    }
    if (status.value === 403) return t('core.error.forbidden');
    if (status.value === 404) return t('core.error.not_found_path', { path: page.url.split('?')[0] });
    if (status.value === 419) return t('core.error.expired');
    return t('core.error.server');
});
const code = computed(() => t('core.error.code', { status: status.value }));
const note = computed(() =>
    sentReference.value ? t('core.denied.reference', { reference: sentReference.value }) : undefined,
);

function onSent() {
    sentReference.value = shared.value.flash.access_request ?? '';
}

function back() {
    if (window.history.length > 1) window.history.back();
    else window.location.assign(home.value);
}
</script>

<template>
    <ShellLayout v-if="signedIn" :title="title">
        <template #header />
        <StatusPanel :icon="icon" :code="code" :title="title" :description="description" :note="note">
            <template v-if="status === 404">
                <BaseButton variant="secondary" icon="arrow-left" @click="back">{{
                    t('core.error.previous')
                }}</BaseButton>
                <BaseButton icon="house" :href="home">{{ t('core.error.back_home') }}</BaseButton>
            </template>
            <template v-else>
                <BaseButton variant="secondary" icon="arrow-left" :href="home">{{
                    t('core.error.back_dashboard')
                }}</BaseButton>
                <template v-if="status === 403 && denied">
                    <BaseButton v-if="sentReference !== null" variant="secondary" icon="check" disabled>{{
                        t('core.denied.sent')
                    }}</BaseButton>
                    <BaseButton v-else icon="send" @click="requesting = true">{{
                        t('core.denied.request')
                    }}</BaseButton>
                </template>
            </template>
        </StatusPanel>
        <RequestAccessDialog v-if="denied" v-model:open="requesting" :denied="denied" @sent="onSent" />
    </ShellLayout>
    <div v-else class="min-h-screen bg-bg p-6 font-sans text-text-primary">
        <Head :title="title" />
        <StatusPanel :icon="icon" :code="code" :title="title" :description="description">
            <BaseButton v-if="status === 404" variant="secondary" icon="arrow-left" @click="back">{{
                t('core.error.previous')
            }}</BaseButton>
            <BaseButton icon="house" href="/">{{ t('core.error.back_home') }}</BaseButton>
        </StatusPanel>
    </div>
</template>
