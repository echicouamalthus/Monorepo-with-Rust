<script setup lang="ts">
/**
 * `GET /two-factor/setup` (S06, D-117) : la 2FA exigée par un rôle, en trois étapes. Scanner le
 * QR code, saisir le premier code, conserver les 10 codes de secours ; « Terminer » mène à
 * l'espace du compte. Toute autre page renvoie ici tant que la 2FA n'est pas active.
 */
import { router, useForm } from '@inertiajs/vue3';
import { computed, ref } from 'vue';

import type { PropsOf } from '@contracts';
import { BaseButton, BaseCheckbox, BaseIcon, OtpInput } from '@app/ui';

import { useTranslate } from '../../../core/ui/composables/useLocale';
import { useShared } from '../../../core/ui/composables/useShared';
import AuthLayout from '../../../core/ui/layouts/AuthLayout.vue';
import RecoveryCodes from '../components/RecoveryCodes.vue';
import TwoFactorMethodSelect from '../components/TwoFactorMethodSelect.vue';

const props = defineProps<PropsOf<'auth/two_factor_setup'>>();

const shared = useShared();
const { t, tr } = useTranslate();
const form = useForm({ code: '' });
const verifying = ref(false);
const kept = ref(false);

const step = computed(() => (props.recovery_codes.length ? 3 : verifying.value ? 2 : 1));
// statiques: autorisé — les trois étapes fixes de l'assistant S06, pas une liste métier.
const steps = computed(() => [
    { n: 1, label: t('auth.two_factor.step_scan') },
    { n: 2, label: t('auth.two_factor.step_verify') },
    { n: 3, label: t('auth.two_factor.step_codes') },
]);

function confirm() {
    if (form.processing) return;
    form.post('/two-factor/confirmation', { preserveScroll: true, onError: () => form.reset('code') });
}

function finish() {
    router.visit(props.home);
}

function logout() {
    router.post('/logout');
}
</script>

<template>
    <AuthLayout
        :title="t('auth.two_factor.setup_title')"
        :subtitle="t('auth.two_factor.setup_subtitle')"
        :panel-title="t('auth.two_factor.setup_panel_title')"
        :panel-lead="t('auth.two_factor.setup_panel_lead')"
    >
        <ol :aria-label="t('auth.two_factor.steps')" class="flex items-center gap-2">
            <template v-for="(item, index) in steps" :key="item.n">
                <li
                    class="flex items-center gap-2 text-[13px] font-semibold"
                    :class="item.n <= step ? 'text-text-primary' : 'text-text-muted'"
                    :aria-current="item.n === step ? 'step' : undefined"
                >
                    <span
                        class="flex size-6 shrink-0 items-center justify-center rounded-full text-xs"
                        :class="
                            item.n < step
                                ? 'bg-success text-on-accent'
                                : item.n === step
                                  ? 'bg-accent text-on-accent'
                                  : 'border border-border text-text-muted'
                        "
                    >
                        <BaseIcon v-if="item.n < step" name="check" :size="14" />
                        <template v-else>{{ item.n }}</template>
                    </span>
                    {{ item.label }}
                </li>
                <span v-if="index < steps.length - 1" class="h-px flex-1 bg-border" aria-hidden="true" />
            </template>
        </ol>

        <div v-if="step === 1 && setup" class="flex flex-col items-center gap-4">
            <TwoFactorMethodSelect id="setup-method" class="w-full" :methods="setup.methods" />
            <p class="text-sm leading-normal text-text-muted">{{ t('auth.two_factor.scan_help') }}</p>
            <!-- SVG produit par le serveur (crate qrcode), sans contenu fourni par l'utilisateur. -->
            <div
                role="img"
                :aria-label="t('auth.two_factor.qr_alt')"
                class="size-48 rounded-card bg-white p-3 [&>svg]:size-full"
                v-html="setup.qr_svg"
            />
            <p class="text-center text-[13px] text-text-muted">
                {{ t('auth.two_factor.manual', { secret: setup.secret }) }}
            </p>
            <BaseButton class="w-full" @click="verifying = true">{{ t('auth.two_factor.continue') }}</BaseButton>
        </div>

        <form v-else-if="step === 2" class="flex flex-col gap-5" @submit.prevent="confirm">
            <p class="text-sm leading-normal text-text-muted">
                {{ t('auth.two_factor.verify_help', { app: shared.name }) }}
            </p>
            <OtpInput
                id="setup-code"
                v-model="form.code"
                autofocus
                :label="t('auth.two_factor.code_label')"
                :digit-label="t('auth.two_factor.digit', { n: '{n}' })"
                :error="tr(form.errors.code)"
                @complete="confirm"
            />
            <BaseButton type="submit" class="w-full" :loading="form.processing">{{
                t('auth.two_factor.step_verify')
            }}</BaseButton>
            <button
                type="button"
                class="self-center text-[13px] font-semibold text-accent-text transition-colors duration-150 hover:text-text-primary"
                @click="verifying = false"
            >
                {{ t('auth.two_factor.back_to_qr') }}
            </button>
        </form>

        <div v-else-if="step === 3" class="flex flex-col gap-5">
            <p class="text-sm leading-normal text-text-muted">{{ t('auth.two_factor.codes_help') }}</p>
            <RecoveryCodes :codes="recovery_codes" copyable />
            <BaseCheckbox id="kept" v-model="kept" :label="t('auth.two_factor.kept')" />
            <BaseButton class="w-full" :disabled="!kept" @click="finish">{{ t('auth.two_factor.finish') }}</BaseButton>
        </div>

        <template #footer>
            <button
                type="button"
                class="text-[13px] font-semibold text-text-muted transition-colors duration-150 hover:text-text-primary"
                @click="logout"
            >
                {{ t('auth.two_factor.logout') }}
            </button>
        </template>
    </AuthLayout>
</template>
