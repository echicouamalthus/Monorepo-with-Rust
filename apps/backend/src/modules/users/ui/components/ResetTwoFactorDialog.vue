<script setup lang="ts">
/**
 * M64 : réinitialiser la double authentification d'un compte (téléphone perdu, D-121), dans la
 * boîte de confirmation M43. « Déconnecter ses sessions actives » est cochée par défaut.
 */
import { useForm } from '@inertiajs/vue3';
import { computed, watch } from 'vue';

import type { UserFile } from '@contracts';
import { BaseCheckbox, ConfirmDialog } from '@app/ui';

import { useTranslate } from '../../../core/ui/composables/useLocale';

const props = defineProps<{ file: UserFile }>();
const open = defineModel<boolean>('open', { default: false });

const { t, tr } = useTranslate();
const form = useForm({ sign_out: true });
watch(open, (value) => {
    if (value) {
        form.reset();
        form.clearErrors();
    }
});

const name = computed(() => props.file.first_name);
const sessions = computed(() => props.file.sessions.length);
const description = computed(() =>
    [
        t('users.two_factor_reset.description'),
        props.file.two_factor_required_by
            ? t('users.two_factor_reset.required_by', { role: props.file.two_factor_required_by, name: name.value })
            : t('users.two_factor_reset.optional', { name: name.value }),
        t('users.two_factor_reset.audit'),
    ].join(' '),
);
const refusal = computed(() => (form.errors as Record<string, string | undefined>).user);

function confirm() {
    if (form.processing) return;
    form.transform((data) => ({ sign_out: sessions.value > 0 && data.sign_out })).post(
        `/admin/users/${props.file.id}/two-factor-reset`,
        { preserveScroll: true, onSuccess: () => (open.value = false) },
    );
}
</script>

<template>
    <ConfirmDialog
        v-model:open="open"
        :title="t('users.two_factor_reset.title', { name })"
        :description="description"
        :confirm-label="t('users.two_factor_reset.submit')"
        :cancel-label="t('core.common.cancel')"
        badge-icon="shield-off"
        confirm-icon="rotate-ccw"
        :processing="form.processing"
        @confirm="confirm"
    >
        <BaseCheckbox
            v-if="sessions > 0"
            id="two-factor-reset-sign-out"
            v-model="form.sign_out"
            :label="
                sessions > 1
                    ? t('users.two_factor_reset.sign_out_many', { count: sessions })
                    : t('users.two_factor_reset.sign_out_one')
            "
            :description="t('users.two_factor_reset.sign_out_hint')"
        />
        <p v-if="refusal" class="text-xs text-danger">{{ tr(refusal) }}</p>
    </ConfirmDialog>
</template>
