<script setup lang="ts">
/** E23 : lien d'invitation expiré, révoqué, déjà utilisé ou inconnu. L'administrateur renvoie depuis S27. */
import type { PropsOf } from '@contracts';
import { BaseButton, BaseIcon } from '@app/ui';

import { useTranslate } from '../../../../core/ui/composables/useLocale';
import AuthLayout from '../../../../core/ui/layouts/AuthLayout.vue';

defineProps<PropsOf<'users/invitations/invalid'>>();

const { t, tr } = useTranslate();
</script>

<template>
    <AuthLayout
        :title="t('users.invitation.invalid_title')"
        :subtitle="t('users.invitation.invalid_subtitle')"
        :panel-title="t('users.invitation.invalid_panel_title')"
        :panel-lead="t('users.invitation.invalid_panel_lead')"
        back-href="/"
        :back-label="t('auth.login.back')"
    >
        <div role="status" class="flex gap-3 rounded-md border border-warning/40 bg-warning-soft px-4 py-3">
            <BaseIcon name="clock-alert" :size="18" class="shrink-0 text-warning" />
            <div class="flex flex-col gap-1">
                <p class="text-sm font-semibold">{{ tr(reason) }}</p>
                <p class="text-[13px] text-text-muted">{{ t('users.invitation.invalid_hint') }}</p>
            </div>
        </div>
        <BaseButton variant="secondary" href="/login" class="w-full">{{
            t('users.invitation.go_to_login')
        }}</BaseButton>
    </AuthLayout>
</template>
