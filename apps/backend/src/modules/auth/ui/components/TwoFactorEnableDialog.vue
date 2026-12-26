<script setup lang="ts">
/**
 * M61 « Activer la double authentification » (Mon profil) : à l'ouverture, le serveur prépare
 * le secret (QR code et saisie manuelle) ; le premier code l'active et remet les 10 codes de
 * secours, montrés une seule fois (étape 3).
 */
import { router, useForm } from '@inertiajs/vue3';
import { ref, watch } from 'vue';

import { BaseButton, BaseIcon, BaseInput, FormDialog } from '@app/ui';

import { useTranslate } from '../../../core/ui/composables/useLocale';
import { useShared } from '../../../core/ui/composables/useShared';
import type { TwoFactorSetup } from '@contracts';
import RecoveryCodes from './RecoveryCodes.vue';
import TwoFactorMethodSelect from './TwoFactorMethodSelect.vue';

const open = defineModel<boolean>('open', { default: false });

const shared = useShared();
const { t, tr } = useTranslate();
const form = useForm({ code: '' });
const codes = ref<string[]>([]);
// Le flash ne vit qu'une réponse : le QR code reste affiché après un code refusé.
const setup = ref<TwoFactorSetup | null>(null);

watch(open, (value) => {
    if (!value) return;
    codes.value = [];
    setup.value = null;
    form.reset();
    form.clearErrors();
    router.post(
        '/two-factor',
        {},
        {
            preserveScroll: true,
            preserveState: true,
            onSuccess: () => (setup.value = shared.value.flash.two_factor_setup),
        },
    );
});

function submit() {
    if (codes.value.length) {
        open.value = false;
        return;
    }
    form.post('/two-factor/confirmation', {
        preserveScroll: true,
        preserveState: true,
        onSuccess: () => (codes.value = shared.value.flash.recovery_codes ?? []),
    });
}
</script>

<template>
    <FormDialog
        v-model:open="open"
        :title="t('auth.two_factor.enable_title')"
        :description="codes.length ? t('auth.two_factor.enable_step3') : t('auth.two_factor.enable_step2')"
        :close-label="t('core.common.close')"
        @submit="submit"
    >
        <template v-if="codes.length">
            <p role="status" class="flex items-center gap-2 text-sm font-semibold text-success">
                <BaseIcon name="shield-check" :size="18" />{{ t('auth.two_factor.enabled') }}
            </p>
            <RecoveryCodes :codes="codes" />
            <p class="text-xs leading-normal text-text-muted">{{ t('auth.two_factor.codes_note') }}</p>
        </template>
        <template v-else>
            <TwoFactorMethodSelect v-if="setup" id="enable-method" :methods="setup.methods" />
            <div class="flex gap-5">
                <div
                    v-if="setup"
                    role="img"
                    :aria-label="t('auth.two_factor.qr_alt')"
                    class="size-36 shrink-0 rounded-card bg-white p-2.5 [&>svg]:size-full"
                    v-html="setup.qr_svg"
                />
                <div v-else class="size-36 shrink-0 animate-pulse rounded-card bg-surface-raised" />
                <div class="flex min-w-0 flex-col justify-center gap-2">
                    <p class="text-sm font-semibold">{{ t('auth.two_factor.enable_scan') }}</p>
                    <p class="text-[13px] leading-normal text-text-muted">{{ t('auth.two_factor.scan_help') }}</p>
                    <p v-if="setup" class="text-[13px] text-text-muted">
                        {{ t('auth.two_factor.manual', { secret: setup.secret }) }}
                    </p>
                </div>
            </div>
            <BaseInput
                id="enable-code"
                v-model="form.code"
                autocomplete="one-time-code"
                required
                :label="t('auth.two_factor.enable_code')"
                :hint="t('auth.two_factor.enable_next')"
                :error="tr(form.errors.code)"
            />
        </template>
        <template #footer>
            <template v-if="codes.length">
                <BaseButton type="submit">{{ t('auth.two_factor.finish') }}</BaseButton>
            </template>
            <template v-else>
                <BaseButton variant="ghost" @click="open = false">{{ t('core.common.cancel') }}</BaseButton>
                <BaseButton type="submit" icon="shield-check" :loading="form.processing" :disabled="!setup">
                    {{ t('auth.two_factor.enable_submit') }}
                </BaseButton>
            </template>
        </template>
    </FormDialog>
</template>
