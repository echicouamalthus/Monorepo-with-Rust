<script setup lang="ts">
/**
 * M62 « Gérer la double authentification » : le mot de passe actuel, puis régénérer les codes de
 * secours ou désactiver la 2FA. Quand un rôle l'exige (D-117), « Désactiver » est grisé et dit
 * pourquoi. Les nouveaux codes s'affichent une seule fois, comme à l'activation.
 */
import { useForm } from '@inertiajs/vue3';
import { computed, ref, watch } from 'vue';

import { BaseButton, BaseInput, BaseRadioGroup, FormDialog } from '@app/ui';

import { useTranslate } from '../../../core/ui/composables/useLocale';
import { useShared } from '../../../core/ui/composables/useShared';
import RecoveryCodes from './RecoveryCodes.vue';

const props = defineProps<{ requiredBy: string | null }>();
const open = defineModel<boolean>('open', { default: false });

const shared = useShared();
const { t, tr } = useTranslate();
const form = useForm({ password: '' });
const action = ref('regenerate');
const codes = ref<string[]>([]);

watch(open, (value) => {
    if (!value) return;
    codes.value = [];
    action.value = 'regenerate';
    form.reset();
    form.clearErrors();
});

// statiques: autorisé — les deux actions de M62 sont un choix fixe de la fenêtre, pas une liste métier.
const actions = computed(() => [
    {
        value: 'regenerate',
        label: t('auth.two_factor.regenerate'),
        description: t('auth.two_factor.regenerate_desc'),
    },
    {
        value: 'disable',
        label: t('auth.two_factor.disable'),
        description: props.requiredBy
            ? t('auth.two_factor.required_by_role', { role: props.requiredBy })
            : t('auth.two_factor.disable_desc'),
        disabled: !!props.requiredBy,
    },
]);
const disabling = computed(() => action.value === 'disable');

function submit() {
    if (codes.value.length) {
        open.value = false;
        return;
    }
    const options = { preserveScroll: true, preserveState: true, onFinish: () => form.reset('password') };
    if (disabling.value) {
        form.delete('/two-factor', { ...options, onSuccess: () => (open.value = false) });
    } else {
        form.post('/two-factor/recovery-codes', {
            ...options,
            onSuccess: () => (codes.value = shared.value.flash.recovery_codes ?? []),
        });
    }
}
</script>

<template>
    <FormDialog
        v-model:open="open"
        :title="t('auth.two_factor.manage_title')"
        :description="codes.length ? t('auth.two_factor.regenerated') : t('auth.two_factor.manage_desc')"
        :close-label="t('core.common.close')"
        @submit="submit"
    >
        <template v-if="codes.length">
            <RecoveryCodes :codes="codes" />
            <p class="text-xs leading-normal text-text-muted">{{ t('auth.two_factor.codes_note') }}</p>
        </template>
        <template v-else>
            <BaseInput
                id="manage-password"
                v-model="form.password"
                type="password"
                :reveal-label="t('core.password.reveal')"
                :conceal-label="t('core.password.conceal')"
                autocomplete="current-password"
                required
                :label="t('auth.two_factor.current_password')"
                :error="tr(form.errors.password)"
            />
            <BaseRadioGroup
                id="manage-action"
                v-model="action"
                cards
                hide-label
                :label="t('auth.two_factor.manage_action')"
                :options="actions"
            />
        </template>
        <template #footer>
            <BaseButton v-if="codes.length" type="submit">{{ t('auth.two_factor.finish') }}</BaseButton>
            <template v-else>
                <BaseButton variant="ghost" @click="open = false">{{ t('core.common.cancel') }}</BaseButton>
                <BaseButton
                    type="submit"
                    :variant="disabling ? 'danger' : 'primary'"
                    :icon="disabling ? 'shield-minus' : 'refresh-cw'"
                    :loading="form.processing"
                >
                    {{ disabling ? t('auth.two_factor.disable') : t('auth.two_factor.regenerate_submit') }}
                </BaseButton>
            </template>
        </template>
    </FormDialog>
</template>
