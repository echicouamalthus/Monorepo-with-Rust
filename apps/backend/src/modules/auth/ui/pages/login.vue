<script setup lang="ts">
/**
 * `GET /login` (S01, S01 — Erreur) : identifiants, « Rester connecté », lien vers S03. Après un
 * échec, le bandeau rappelle la limite de D-059. Google et Microsoft attendent T3-04 (D-042) :
 * leur clic annonce « Bientôt ». Avec la 2FA, le serveur enchaîne sur S02.
 */
import { Link, useForm } from '@inertiajs/vue3';
import { computed } from 'vue';

import { BaseButton, BaseCheckbox, BaseIcon, BaseInput } from '@app/ui';

import { useTranslate } from '../../../core/ui/composables/useLocale';
import { useShared } from '../../../core/ui/composables/useShared';
import { useSoon } from '../../../core/ui/composables/useSoon';
import AuthLayout from '../../../core/ui/layouts/AuthLayout.vue';

const shared = useShared();
const { t, tr } = useTranslate();
const soon = useSoon();
const form = useForm({ email: '', password: '', remember: false });

const name = computed(() => shared.value.name);
// Message laissé par une autre page (lien de réinitialisation refusé pour un compte suspendu…).
const status = computed(() => shared.value.flash.status);
// Mauvais identifiants : le bandeau explique, le champ mot de passe porte l'erreur (maquette).
const failed = computed(() => form.errors.email === 'auth.login.failed');

// Comptes du seeder de démonstration (`auth::database::seeders`).
const demo = { accounts: 'admin@example.com, member@example.com', password: 'password' };

function submit() {
    form.post('/login', { onFinish: () => form.reset('password') });
}
</script>

<template>
    <AuthLayout
        :title="t('auth.login.title')"
        :subtitle="t('auth.login.subtitle')"
        :panel-title="t('auth.login.welcome')"
        :panel-lead="t('auth.login.lead', { name })"
        back-href="/"
        :back-label="t('auth.login.back')"
    >
        <form class="flex flex-col gap-5" @submit.prevent="submit">
            <div
                v-if="failed"
                role="alert"
                class="flex gap-3 rounded-card bg-danger-soft p-4 text-[13px] leading-normal"
            >
                <BaseIcon name="circle-alert" :size="18" class="mt-0.5 shrink-0 text-danger" />
                <div class="flex flex-col gap-1">
                    <p class="font-semibold">{{ t('auth.login.error_title') }}</p>
                    <p class="text-text-muted">{{ t('auth.login.error_detail') }}</p>
                </div>
            </div>
            <p v-else-if="status" role="status" class="rounded-md bg-surface-raised px-4 py-3 text-[13px]">
                {{ tr(status) }}
            </p>
            <BaseInput
                id="email"
                v-model="form.email"
                type="email"
                name="email"
                autocomplete="username"
                required
                :label="t('auth.login.email')"
                :error="failed ? undefined : tr(form.errors.email)"
            />
            <BaseInput
                id="password"
                v-model="form.password"
                type="password"
                :reveal-label="t('core.password.reveal')"
                :conceal-label="t('core.password.conceal')"
                name="password"
                autocomplete="current-password"
                required
                :label="t('auth.login.password')"
                :error="failed ? t('auth.login.password_wrong') : tr(form.errors.password)"
            />
            <div class="flex items-center justify-between gap-4">
                <BaseCheckbox id="remember" v-model="form.remember" :label="t('auth.login.remember')" />
                <Link
                    href="/forgot-password"
                    class="text-[13px] font-semibold text-accent-text transition-colors duration-150 hover:text-text-primary"
                    >{{ t('auth.login.forgot') }}</Link
                >
            </div>
            <BaseButton type="submit" class="w-full" :loading="form.processing">{{
                t('auth.login.submit')
            }}</BaseButton>

            <div class="flex items-center gap-3 text-xs text-text-muted" aria-hidden="true">
                <span class="h-px flex-1 bg-border" />
                {{ t('auth.login.or') }}
                <span class="h-px flex-1 bg-border" />
            </div>
            <div class="grid grid-cols-2 gap-3">
                <BaseButton variant="secondary" class="w-full" @click="soon">
                    <svg viewBox="0 0 24 24" class="size-4" aria-hidden="true">
                        <path
                            fill="#4285F4"
                            d="M22.6 12.2c0-.8-.1-1.5-.2-2.2H12v4.2h6a5.1 5.1 0 0 1-2.2 3.4v2.8h3.6c2-1.9 3.2-4.7 3.2-8.2Z"
                        />
                        <path
                            fill="#34A853"
                            d="M12 23c3 0 5.5-1 7.4-2.7l-3.6-2.8c-1 .7-2.3 1.1-3.8 1.1-2.9 0-5.4-2-6.3-4.6H2v2.9A11 11 0 0 0 12 23Z"
                        />
                        <path
                            fill="#FBBC05"
                            d="M5.7 14c-.2-.7-.4-1.3-.4-2s.1-1.4.4-2V7.1H2a11 11 0 0 0 0 9.8L5.7 14Z"
                        />
                        <path
                            fill="#EA4335"
                            d="M12 5.4c1.6 0 3.1.6 4.3 1.7l3.2-3.2A11 11 0 0 0 2 7.1L5.7 10c.9-2.6 3.4-4.6 6.3-4.6Z"
                        />
                    </svg>
                    {{ t('auth.login.google') }}
                </BaseButton>
                <BaseButton variant="secondary" class="w-full" @click="soon">
                    <svg viewBox="0 0 24 24" class="size-4" aria-hidden="true">
                        <path fill="#F25022" d="M2 2h9.5v9.5H2z" />
                        <path fill="#7FBA00" d="M12.5 2H22v9.5h-9.5z" />
                        <path fill="#00A4EF" d="M2 12.5h9.5V22H2z" />
                        <path fill="#FFB900" d="M12.5 12.5H22V22h-9.5z" />
                    </svg>
                    {{ t('auth.login.microsoft') }}
                </BaseButton>
            </div>

            <p class="text-center text-[13px] text-text-muted">{{ t('auth.login.no_account') }}</p>
            <p class="text-center text-xs text-text-muted">{{ t('auth.login.demo', demo) }}</p>
        </form>
    </AuthLayout>
</template>
