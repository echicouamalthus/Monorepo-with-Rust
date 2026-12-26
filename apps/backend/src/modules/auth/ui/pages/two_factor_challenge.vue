<script setup lang="ts">
/**
 * `GET /two-factor-challenge` (S02, S02 — Code de secours) : le code de l'application, ou l'un
 * des codes de secours. « Faire confiance à cet appareil pendant 30 jours » évite la question
 * sur ce navigateur. Le code complet part de lui-même.
 */
import { useForm } from '@inertiajs/vue3';
import { computed, ref } from 'vue';

import { BaseButton, BaseCheckbox, BaseInput, OtpInput } from '@app/ui';

import { useTranslate } from '../../../core/ui/composables/useLocale';
import { useShared } from '../../../core/ui/composables/useShared';
import AuthLayout from '../../../core/ui/layouts/AuthLayout.vue';

const shared = useShared();
const { t, tr } = useTranslate();
const form = useForm({ code: '', recovery: false, trust: false });
const recovery = ref(false);

const name = computed(() => shared.value.name);
const status = computed(() => shared.value.flash.status);

function toggle() {
    recovery.value = !recovery.value;
    form.reset('code');
    form.clearErrors();
}

function submit() {
    if (form.processing) return;
    form.recovery = recovery.value;
    form.post('/two-factor-challenge', { onError: () => form.reset('code') });
}
</script>

<template>
    <AuthLayout
        :title="t('auth.two_factor.title')"
        :subtitle="recovery ? t('auth.two_factor.recovery_subtitle') : t('auth.two_factor.subtitle')"
        :panel-title="t('auth.login.welcome')"
        :panel-lead="t('auth.login.lead', { name })"
        back-href="/login"
        :back-label="t('auth.two_factor.back')"
    >
        <form class="flex flex-col gap-5" @submit.prevent="submit">
            <p v-if="status" role="status" class="rounded-md bg-surface-raised px-4 py-3 text-[13px]">
                {{ tr(status) }}
            </p>
            <BaseInput
                v-if="recovery"
                id="recovery-code"
                v-model="form.code"
                autocomplete="off"
                required
                :label="t('auth.two_factor.recovery_label')"
                :hint="t('auth.two_factor.recovery_hint')"
                :error="tr(form.errors.code)"
            />
            <OtpInput
                v-else
                id="code"
                v-model="form.code"
                autofocus
                :label="t('auth.two_factor.code_label')"
                :digit-label="t('auth.two_factor.digit', { n: '{n}' })"
                :error="tr(form.errors.code)"
                @complete="submit"
            />
            <BaseCheckbox id="trust" v-model="form.trust" :label="t('auth.two_factor.trust')" />
            <BaseButton type="submit" class="w-full" :loading="form.processing">{{
                t('auth.two_factor.submit')
            }}</BaseButton>
            <button
                type="button"
                class="self-center text-[13px] font-semibold text-accent-text transition-colors duration-150 hover:text-text-primary"
                @click="toggle"
            >
                {{ recovery ? t('auth.two_factor.use_app') : t('auth.two_factor.use_recovery') }}
            </button>
        </form>
    </AuthLayout>
</template>
