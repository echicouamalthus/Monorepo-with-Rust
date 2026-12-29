<script setup lang="ts">
/**
 * M63 « Changer le mot de passe » (Mon profil) : l'actuel, puis le nouveau deux fois (la
 * longueur minimale de l'organisation, D-055). Les autres sessions se ferment, celle-ci reste ouverte.
 */
import { useForm } from '@inertiajs/vue3';
import { computed, watch } from 'vue';

import { BaseButton, BaseIcon, BaseInput, FormDialog } from '@app/ui';

import { useTranslate } from '../../../core/ui/composables/useLocale';
import { usePasswordMinLength } from '../../../core/ui/composables/useShared';

const open = defineModel<boolean>('open', { default: false });

const { t, tr } = useTranslate();
const form = useForm({ current_password: '', password: '', password_confirmation: '' });

watch(open, (value) => {
    if (!value) return;
    form.reset();
    form.clearErrors();
});

const min = usePasswordMinLength();
const longEnough = computed(() => form.password.length >= min.value);
const same = computed(() => form.password !== '' && form.password === form.password_confirmation);

function submit() {
    form.put('/account/password', {
        preserveScroll: true,
        onSuccess: () => (open.value = false),
        onFinish: () => form.reset('current_password', 'password', 'password_confirmation'),
    });
}
</script>

<template>
    <FormDialog
        v-model:open="open"
        :title="t('auth.password.dialog_title')"
        :description="t('auth.password.dialog_desc')"
        :close-label="t('core.common.close')"
        @submit="submit"
    >
        <BaseInput
            id="current-password"
            v-model="form.current_password"
            type="password"
            :reveal-label="t('core.password.reveal')"
            :conceal-label="t('core.password.conceal')"
            autocomplete="current-password"
            required
            :label="t('auth.password.current')"
            :error="tr(form.errors.current_password)"
        />
        <BaseInput
            id="new-password"
            v-model="form.password"
            type="password"
            :reveal-label="t('core.password.reveal')"
            :conceal-label="t('core.password.conceal')"
            autocomplete="new-password"
            required
            :label="t('auth.password.new', { min })"
            :error="tr(form.errors.password)"
        />
        <BaseInput
            id="new-password-confirmation"
            v-model="form.password_confirmation"
            type="password"
            :reveal-label="t('core.password.reveal')"
            :conceal-label="t('core.password.conceal')"
            autocomplete="new-password"
            required
            :label="t('auth.password.confirm')"
        />
        <ul class="flex flex-col gap-1.5 text-xs">
            <li class="flex items-center gap-2" :class="longEnough ? 'text-success' : 'text-text-muted'">
                <BaseIcon name="check" :size="14" />{{ t('auth.reset.rule_length', { min }) }}
            </li>
            <li class="flex items-center gap-2" :class="same ? 'text-success' : 'text-text-muted'">
                <BaseIcon name="check" :size="14" />{{ t('auth.reset.rule_same') }}
            </li>
        </ul>
        <template #footer>
            <BaseButton variant="ghost" @click="open = false">{{ t('core.common.cancel') }}</BaseButton>
            <BaseButton type="submit" :loading="form.processing">{{ t('auth.password.save') }}</BaseButton>
        </template>
    </FormDialog>
</template>
