<script setup lang="ts">
/**
 * `GET /reset-password/{token}?email=…` (S04) : nouveau mot de passe depuis le lien envoyé par
 * un administrateur (M23) ou demandé sur S03. Après l'enregistrement, les autres sessions sont
 * fermées et le compte arrive connecté (après son code s'il a la 2FA). Un lien expiré, utilisé
 * ou remplacé affiche son explication et mène à S03 pour en demander un autre.
 */
import { useForm } from '@inertiajs/vue3';
import { computed } from 'vue';

import type { PropsOf } from '@contracts';
import { BaseButton, BaseIcon, BaseInput } from '@app/ui';

import { useTranslate } from '../../../core/ui/composables/useLocale';
import { usePasswordMinLength } from '../../../core/ui/composables/useShared';
import AuthLayout from '../../../core/ui/layouts/AuthLayout.vue';

const props = defineProps<PropsOf<'auth/reset_password'>>();

const { t, tr } = useTranslate();
const form = useForm({ token: props.token, email: props.email, password: '', password_confirmation: '' });

const min = usePasswordMinLength();
const longEnough = computed(() => form.password.length >= min.value);
const same = computed(() => form.password !== '' && form.password === form.password_confirmation);

function submit() {
    form.post('/reset-password', { onFinish: () => form.reset('password', 'password_confirmation') });
}
</script>

<template>
    <AuthLayout
        :title="valid ? t('auth.reset.title') : t('auth.reset.invalid_title')"
        :subtitle="valid ? t('auth.reset.subtitle') : t('auth.reset.invalid')"
        :panel-title="t('auth.reset.panel_title')"
        :panel-lead="t('auth.reset.panel_lead')"
        back-href="/login"
        :back-label="t('auth.reset.back')"
    >
        <form v-if="valid" class="flex flex-col gap-5" @submit.prevent="submit">
            <input type="email" name="email" autocomplete="username" :value="email" readonly hidden />
            <p v-if="form.errors.email" role="alert" class="text-xs text-danger">{{ tr(form.errors.email) }}</p>
            <BaseInput
                id="password"
                v-model="form.password"
                type="password"
                :reveal-label="t('core.password.reveal')"
                :conceal-label="t('core.password.conceal')"
                autocomplete="new-password"
                required
                :label="t('auth.reset.password')"
                :error="tr(form.errors.password)"
            />
            <BaseInput
                id="password_confirmation"
                v-model="form.password_confirmation"
                type="password"
                :reveal-label="t('core.password.reveal')"
                :conceal-label="t('core.password.conceal')"
                autocomplete="new-password"
                required
                :label="t('users.accept.password_confirmation')"
            />
            <ul class="flex flex-col gap-1.5 text-xs">
                <li class="flex items-center gap-2" :class="longEnough ? 'text-success' : 'text-text-muted'">
                    <BaseIcon name="check" :size="14" />{{ t('auth.reset.rule_length', { min }) }}
                </li>
                <li class="flex items-center gap-2" :class="same ? 'text-success' : 'text-text-muted'">
                    <BaseIcon name="check" :size="14" />{{ t('auth.reset.rule_same') }}
                </li>
            </ul>
            <BaseButton type="submit" class="w-full" :loading="form.processing">{{
                t('auth.reset.submit')
            }}</BaseButton>
        </form>
        <BaseButton v-else href="/forgot-password" class="w-full">{{ t('auth.reset.request_new') }}</BaseButton>
    </AuthLayout>
</template>
