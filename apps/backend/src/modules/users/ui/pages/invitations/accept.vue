<script setup lang="ts">
/**
 * `GET /invitations/{token}` (S05) : l'invité confirme son prénom et son nom, pré-remplis depuis
 * son adresse (D-113), choisit son mot de passe et arrive connecté. Google et Microsoft attendent
 * le SSO (D-042) : rien n'est affiché.
 */
import { useForm } from '@inertiajs/vue3';
import { computed } from 'vue';

import type { PropsOf } from '@contracts';
import { BaseButton, BaseIcon, BaseInput } from '@app/ui';

import { useLocale, useTranslate } from '../../../../core/ui/composables/useLocale';
import { usePasswordMinLength } from '../../../../core/ui/composables/useShared';
import AuthLayout from '../../../../core/ui/layouts/AuthLayout.vue';

const props = defineProps<PropsOf<'users/invitations/accept'>>();

const { t, tr } = useTranslate();
const passwordMin = usePasswordMinLength();
const { locale } = useLocale();
const form = useForm({
    first_name: props.first_name,
    last_name: props.last_name,
    password: '',
    password_confirmation: '',
});

const title = computed(() =>
    form.first_name.trim() ? t('users.accept.title_name', { name: form.first_name.trim() }) : t('users.accept.title'),
);
const subtitle = computed(() => {
    const values = { inviter: props.inviter ?? '', roles: props.roles.join(', ') };
    if (props.inviter && props.roles.length) return t('users.accept.subtitle_roles', values);
    if (props.inviter) return t('users.accept.subtitle', values);
    return t('users.accept.subtitle_plain');
});
const expires = computed(() =>
    new Date(props.expires_at).toLocaleString(locale.value, { dateStyle: 'short', timeStyle: 'short' }),
);

function submit() {
    form.post(`/invitations/${props.token}`, { onFinish: () => form.reset('password', 'password_confirmation') });
}
</script>

<template>
    <AuthLayout
        :title="title"
        :subtitle="subtitle"
        :panel-title="t('users.accept.panel_title')"
        :panel-lead="t('users.accept.panel_lead')"
        back-href="/"
        :back-label="t('auth.login.back')"
    >
        <form class="flex flex-col gap-5" @submit.prevent="submit">
            <div class="grid grid-cols-2 gap-3">
                <BaseInput
                    id="first_name"
                    v-model="form.first_name"
                    autocomplete="given-name"
                    required
                    :label="t('users.accept.first_name')"
                    :error="tr(form.errors.first_name)"
                />
                <BaseInput
                    id="last_name"
                    v-model="form.last_name"
                    autocomplete="family-name"
                    required
                    :label="t('users.accept.last_name')"
                    :error="tr(form.errors.last_name)"
                />
            </div>
            <BaseInput
                id="email"
                :model-value="email"
                type="email"
                autocomplete="username"
                readonly
                :label="t('users.accept.email')"
                :hint="t('users.accept.email_hint')"
            />
            <BaseInput
                id="password"
                v-model="form.password"
                type="password"
                :reveal-label="t('core.password.reveal')"
                :conceal-label="t('core.password.conceal')"
                autocomplete="new-password"
                required
                :label="t('users.accept.password', { min: passwordMin })"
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
            <p class="flex items-center gap-2 text-xs text-text-muted">
                <BaseIcon name="clock" :size="14" />{{ t('users.accept.expires', { date: expires }) }}
            </p>
            <BaseButton type="submit" class="w-full" :loading="form.processing">{{
                t('users.accept.submit')
            }}</BaseButton>
        </form>
    </AuthLayout>
</template>
