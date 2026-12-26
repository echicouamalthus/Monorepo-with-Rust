<script setup lang="ts">
/**
 * `GET /forgot-password` (S03, S03 — Lien envoyé) : l'adresse, puis la même réponse que le
 * compte existe ou non. « Renvoyer le lien » repart avec l'adresse saisie ; un second lien dans
 * la minute n'est pas envoyé (le premier reste le bon).
 */
import { useForm } from '@inertiajs/vue3';

import type { PropsOf } from '@contracts';
import { BaseButton, BaseIcon, BaseInput } from '@app/ui';

import { useTranslate } from '../../../core/ui/composables/useLocale';
import AuthLayout from '../../../core/ui/layouts/AuthLayout.vue';

const props = defineProps<PropsOf<'auth/forgot_password'>>();

const { t, tr } = useTranslate();
const form = useForm({ email: '' });

function submit() {
    form.post('/forgot-password');
}

function resend() {
    if (!props.sent) return;
    form.email = props.sent.email;
    form.post('/forgot-password', { preserveScroll: true });
}
</script>

<template>
    <AuthLayout
        :title="sent ? t('auth.forgot.sent_title') : t('auth.forgot.title')"
        :subtitle="sent ? t('auth.forgot.sent_subtitle', { email: sent.masked }) : t('auth.forgot.subtitle')"
        :panel-title="t('auth.forgot.panel_title')"
        :panel-lead="t('auth.forgot.panel_lead')"
        back-href="/login"
        :back-label="t('auth.forgot.back')"
    >
        <div v-if="sent" class="flex flex-col gap-5">
            <div role="status" class="flex gap-3 rounded-card bg-success-soft p-4 text-[13px] leading-normal">
                <BaseIcon name="circle-check" :size="18" class="mt-0.5 shrink-0 text-success" />
                <div class="flex flex-col gap-1">
                    <p class="font-semibold">{{ t('auth.forgot.sent_badge') }}</p>
                    <p class="text-text-muted">{{ t('auth.forgot.sent_hint') }}</p>
                </div>
            </div>
            <p v-if="form.errors.email" role="alert" class="text-xs text-danger">{{ tr(form.errors.email) }}</p>
            <BaseButton variant="secondary" icon="send" class="w-full" :loading="form.processing" @click="resend">{{
                t('auth.forgot.resend')
            }}</BaseButton>
        </div>
        <form v-else class="flex flex-col gap-5" @submit.prevent="submit">
            <BaseInput
                id="email"
                v-model="form.email"
                type="email"
                name="email"
                autocomplete="username"
                required
                :label="t('auth.login.email')"
                :error="tr(form.errors.email)"
            />
            <BaseButton type="submit" class="w-full" :loading="form.processing">{{
                t('auth.forgot.submit')
            }}</BaseButton>
        </form>
    </AuthLayout>
</template>
