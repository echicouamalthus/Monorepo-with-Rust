<script setup lang="ts">
/**
 * `GET /password/change` (S07) : un compte au mot de passe temporaire choisit le sien et confirme
 * son prénom et son nom (D-114). Toute autre page y renvoie tant que ce n'est pas fait.
 */
import { router, useForm } from '@inertiajs/vue3';

import type { PropsOf } from '@contracts';
import { BaseButton, BaseIcon, BaseInput } from '@app/ui';

import { useTranslate } from '../../../core/ui/composables/useLocale';
import { usePasswordMinLength } from '../../../core/ui/composables/useShared';
import AuthLayout from '../../../core/ui/layouts/AuthLayout.vue';

const props = defineProps<PropsOf<'auth/password_change'>>();

const { t, tr } = useTranslate();
const passwordMin = usePasswordMinLength();
const form = useForm({
    first_name: props.first_name,
    last_name: props.last_name,
    password: '',
    password_confirmation: '',
});

function submit() {
    form.put('/password/change', { onFinish: () => form.reset('password', 'password_confirmation') });
}

function logout() {
    router.post('/logout');
}
</script>

<template>
    <AuthLayout
        :title="t('auth.password.change_title')"
        :subtitle="t('auth.password.change_subtitle')"
        :panel-title="t('auth.password.change_panel_title')"
        :panel-lead="t('auth.password.change_panel_lead')"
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
                :hint="t('auth.password.email_hint')"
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
                <BaseIcon name="shield-check" :size="14" />{{ t('auth.password.change_note') }}
            </p>
            <BaseButton type="submit" class="w-full" :loading="form.processing">{{
                t('auth.password.change_submit')
            }}</BaseButton>
        </form>

        <template #footer>
            <button
                type="button"
                class="text-[13px] font-semibold text-text-muted transition-colors duration-150 hover:text-text-primary"
                @click="logout"
            >
                {{ t('core.shell.logout') }}
            </button>
        </template>
    </AuthLayout>
</template>
