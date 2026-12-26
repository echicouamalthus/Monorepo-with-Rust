<script setup lang="ts">
/**
 * M23 : réinitialiser le mot de passe. « Envoyer un lien par email » (S04, valable 60 minutes)
 * ou « Générer un mot de passe temporaire » (E24, à changer à la première connexion, D-114).
 * « Réinitialiser aussi la double authentification » (D-121) n'apparaît qu'avec le droit
 * `users.reset_two_factor` et une 2FA active.
 */
import { useForm } from '@inertiajs/vue3';
import { computed, watch } from 'vue';

import type { UserFile } from '@contracts';
import { BaseButton, BaseCheckbox, BaseRadioGroup, FormDialog } from '@app/ui';

import { useTranslate } from '../../../core/ui/composables/useLocale';

const props = defineProps<{ file: UserFile }>();
const open = defineModel<boolean>('open', { default: false });

const { t, tr } = useTranslate();
const form = useForm({ method: 'link', sign_out: true, reset_two_factor: false });
watch(open, (value) => {
    if (value) {
        form.reset();
        form.clearErrors();
    }
});
const canResetMfa = computed(() => props.file.can.reset_two_factor && props.file.mfa_enabled);

// statiques: autorisé — les deux méthodes de M23 sont un choix fixe du formulaire (D-114), pas une liste métier.
const methods = computed(() => [
    {
        value: 'link',
        label: t('users.password_reset.method_link'),
        description: t('users.password_reset.method_link_hint', { email: props.file.email }),
    },
    {
        value: 'temporary',
        label: t('users.password_reset.method_temporary'),
        description: t('users.password_reset.method_temporary_hint'),
    },
]);
const temporary = computed(() => form.method === 'temporary');
const sessions = computed(() => props.file.sessions.length);
const refusal = computed(() => (form.errors as Record<string, string | undefined>).user);

function submit() {
    form.post(`/admin/users/${props.file.id}/password-reset`, {
        preserveScroll: true,
        onSuccess: () => (open.value = false),
    });
}
</script>

<template>
    <FormDialog
        v-model:open="open"
        :title="t('users.password_reset.title', { name: file.first_name })"
        :description="
            temporary ? t('users.password_reset.description_temporary') : t('users.password_reset.description_link')
        "
        :close-label="t('core.common.close')"
        @submit="submit"
    >
        <BaseRadioGroup
            id="reset-method"
            v-model="form.method"
            :label="t('users.password_reset.method')"
            :options="methods"
        />
        <div class="flex flex-col gap-2.5">
            <span class="text-[13px] font-medium">{{ t('users.password_reset.options') }}</span>
            <BaseCheckbox
                id="reset-sign-out"
                v-model="form.sign_out"
                :label="
                    sessions > 1
                        ? t('users.password_reset.sign_out_many', { count: sessions })
                        : t('users.password_reset.sign_out_one')
                "
            />
            <BaseCheckbox
                v-if="canResetMfa"
                id="reset-mfa"
                v-model="form.reset_two_factor"
                :label="t('users.password_reset.reset_mfa')"
                :description="t('users.password_reset.reset_mfa_hint')"
            />
        </div>
        <p v-if="refusal" class="text-xs text-danger">{{ tr(refusal) }}</p>
        <template #footer>
            <BaseButton variant="ghost" @click="open = false">{{ t('core.common.cancel') }}</BaseButton>
            <BaseButton type="submit" :icon="temporary ? 'key-round' : 'send'" :loading="form.processing">
                {{ temporary ? t('users.password_reset.submit_temporary') : t('users.password_reset.submit_link') }}
            </BaseButton>
        </template>
    </FormDialog>
</template>
