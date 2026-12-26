<script setup lang="ts">
/**
 * Cadre commun des onglets de la fiche utilisateur (S21, S28, S23, S24) : en-tête (avatar, statut,
 * rôles, Suspendre ou Réactiver), bandeau E21, onglets venus du serveur, carte latérale
 * Sécurité, Sessions actives (M26) et Équipes sur chaque onglet. L'équipe vient de la maquette
 * jusqu'à U4 (D-116). En mode compte (`file.account`, Mon profil S60), la carte Sécurité ouvre
 * M61, M62 et M63, et « Déconnecter toutes les sessions » garde celle-ci. Sur la fiche d'un autre
 * compte, elle ouvre M64 « Réinitialiser la double authentification » (D-121).
 */
import { router, usePage } from '@inertiajs/vue3';
import { computed, onMounted, ref, watch } from 'vue';

import type { DeviceSession, UserFile } from '@contracts';
import { BaseAvatar, BaseBadge, BaseButton, BaseIcon, BaseTooltip, RoleTag, TabsBar } from '@app/ui';

import ConfirmAction from '../../../core/ui/components/ConfirmAction.vue';
import type { ConfirmRequest } from '../../../core/ui/components/confirm';
import { useLastSeen } from '../../../core/ui/composables/useLastSeen';
import { useLocale, useTranslate } from '../../../core/ui/composables/useLocale';
import ShellLayout from '../../../core/ui/layouts/ShellLayout.vue';
import { monthYear, referenceLabel, shortDate } from '../file';
import { statusLabel, statusVariant } from '../status';
import AvatarDialog from './AvatarDialog.vue';
import ChangePasswordDialog from '../../../auth/ui/components/ChangePasswordDialog.vue';
import TwoFactorEnableDialog from '../../../auth/ui/components/TwoFactorEnableDialog.vue';
import TwoFactorManageDialog from '../../../auth/ui/components/TwoFactorManageDialog.vue';
import IssuedPasswordsDialog from './IssuedPasswordsDialog.vue';
import ResetPasswordDialog from './ResetPasswordDialog.vue';
import ResetTwoFactorDialog from './ResetTwoFactorDialog.vue';
import SuspendDialog from './SuspendDialog.vue';

const props = withDefaults(defineProps<{ file: UserFile; aside?: boolean }>(), { aside: true });

const { t, tr } = useTranslate();
const { locale } = useLocale();
const lastSeen = useLastSeen();
const suspending = ref(false);
const resetting = ref(false);
const resettingMfa = ref(false);
const changingPhoto = ref(false);
const enablingMfa = ref(false);
const managingMfa = ref(false);
const changingPassword = ref(false);
// Une fois le compte suspendu, le serveur n'envoie plus les options de M21 : la fenêtre disparaît
// avant d'avoir pu se fermer elle-même, on la referme donc à chaque changement de statut.
watch(
    () => props.file.status,
    () => (suspending.value = false),
);
const page = usePage();
// Refus d'un garde-fou (RG-08, RG-09…) renvoyé par une action sans formulaire (M25, M26, Réactiver).
const refusal = computed(() => (page.props.errors as Record<string, string | undefined> | undefined)?.user);
const confirm = ref<ConfirmRequest | null>(null);

const tabs = computed(() => props.file.tabs.map((tab) => ({ ...tab, label: tr(tab.label) })));
// Mon profil : « Mon espace › Mon profil › Onglet » ; la fiche : son nom après « Utilisateurs ».
const crumbs = computed(() => {
    if (!props.file.account) return [{ label: props.file.name }];
    const active = tabs.value.find((tab) => tab.active);
    // statiques: autorisé — le fil d'Ariane de Mon profil, pas une liste d'options.
    return [
        { label: t('users.account_page.space') },
        { label: t('users.account_page.title'), href: props.file.base_url },
        ...(active ? [{ label: active.label }] : []),
    ];
});
const meta = computed(() =>
    [
        props.file.email,
        props.file.team &&
            (props.file.team.lead
                ? t('users.file.team_lead', { team: props.file.team.name })
                : t('users.file.team_member', { team: props.file.team.name })),
        t('users.file.member_since', { date: monthYear(props.file.member_since, locale.value) }),
        props.file.mfa_enabled && t('users.file.mfa_on'),
    ]
        .filter(Boolean)
        .join(' · '),
);
// « Actuelle » : la session de cette requête, ou une session active il y a moins de 5 minutes.
function activeNow(session: DeviceSession): boolean {
    if (session.current) return true;
    if (!session.last_active_at) return false;
    return Date.now() - new Date(session.last_active_at).getTime() < 5 * 60_000;
}
function sessionLine(session: DeviceSession): string {
    const parts = activeNow(session)
        ? [session.city, session.ip_address]
        : [lastSeen(session.last_active_at, t('users.sessions.never_used')), session.city ?? session.ip_address];
    return parts.filter(Boolean).join(' · ');
}
const canSuspend = computed(() => props.file.can.suspend && !props.file.is_me && props.file.status === 'active');
// Le menu ⋯ de la liste (M20) ouvre M21 ou M23 ici : `?action=suspend` ou `?action=reset_password`.
onMounted(() => {
    const url = new URL(window.location.href);
    const action = url.searchParams.get('action');
    if (!action) return;
    if (action === 'suspend' && canSuspend.value) suspending.value = true;
    if (action === 'reset_password' && props.file.can.reset_password) resetting.value = true;
    url.searchParams.delete('action');
    // Visite côté client : l'URL perd `action` sans requête, un rechargement ne rouvre rien.
    router.replace({ url: url.pathname + url.search + url.hash, preserveState: true, preserveScroll: true });
});
// M64 : la fenêtre disparaît avec le lien, une fois la 2FA réinitialisée.
const canResetMfa = computed(() => !props.file.account && props.file.can.reset_two_factor && props.file.mfa_enabled);
const canReactivate = computed(
    () => props.file.can.suspend && (props.file.status === 'suspended' || props.file.status === 'deactivated'),
);
const banner = computed(() => {
    const banner = props.file.banner;
    if (!banner) return null;
    const values = {
        date: shortDate(banner.since, locale.value),
        by: banner.by ?? t('users.file.system'),
        reason: referenceLabel(banner.reason, locale.value),
    };
    return {
        title:
            banner.status === 'deactivated'
                ? t('users.file.deactivated_banner', values)
                : t('users.file.suspended_banner', values),
        detail:
            banner.status === 'deactivated'
                ? t('users.file.deactivated_detail')
                : banner.ends_at
                  ? t('users.file.suspended_until', { date: shortDate(banner.ends_at, locale.value) })
                  : t('users.file.suspended_manual'),
        comment: banner.comment,
    };
});

// Réactiver ne détruit rien : pas de confirmation, le toast annonce le résultat.
function reactivate() {
    router.post(`/admin/users/${props.file.id}/reactivation`, {}, { preserveScroll: true });
}

// M26 : « 2 appareils seront déconnectés : Chrome · Windows et Application iOS. »
function signOutAll() {
    // Depuis Mon profil, la session en cours reste ouverte.
    const closing = props.file.account
        ? props.file.sessions.filter((session) => !session.current)
        : props.file.sessions;
    const devices = closing.map((session) => tr(session.device));
    const list = new Intl.ListFormat(locale.value, { type: 'conjunction' }).format(devices);
    const count =
        devices.length > 1
            ? t('users.sessions.sign_out_many', { count: devices.length, devices: list })
            : t('users.sessions.sign_out_one', { devices: list });
    const again = props.file.account
        ? ''
        : props.file.mfa_enabled
          ? t('users.sessions.sign_in_again_mfa', { name: props.file.first_name })
          : t('users.sessions.sign_in_again', { name: props.file.first_name });
    confirm.value = {
        title: t('users.sessions.sign_out_title', { name: props.file.first_name }),
        description: `${count} ${again}`.trim(),
        confirmLabel: t('users.sessions.sign_out_confirm'),
        icon: 'log-out',
        badgeIcon: 'log-out',
        href: `${props.file.base_url}/sign-outs`,
        method: 'post',
    };
}

defineExpose({ signOutAll, activeNow });
</script>

<template>
    <ShellLayout :title="file.account ? t('users.account_page.title') : file.name" :crumbs="crumbs">
        <template #header>
            <div class="flex flex-wrap items-center justify-between gap-6">
                <div class="flex min-w-0 items-center gap-5">
                    <span class="relative shrink-0">
                        <BaseAvatar :name="file.name" :src="file.avatar_url" size="lg" />
                        <BaseTooltip v-if="file.can.update" :label="t('users.avatar.change')">
                            <button
                                type="button"
                                class="absolute -right-1 -bottom-1 flex size-7 items-center justify-center rounded-full border-[3px] border-bg bg-accent text-on-accent hover:bg-accent-strong"
                                :aria-label="t('users.avatar.change')"
                                @click="changingPhoto = true"
                            >
                                <BaseIcon name="camera" :size="14" />
                            </button>
                        </BaseTooltip>
                    </span>
                    <div class="flex min-w-0 flex-col gap-2">
                        <div class="flex flex-wrap items-center gap-3">
                            <h1 class="text-[32px] leading-tight font-semibold tracking-[-0.6px]">{{ file.name }}</h1>
                            <BaseBadge :variant="statusVariant[file.status]" dot>{{
                                t(statusLabel[file.status])
                            }}</BaseBadge>
                        </div>
                        <p class="text-[13px] text-text-muted">{{ meta }}</p>
                        <span v-if="file.roles.length" class="flex flex-wrap gap-1.5">
                            <RoleTag
                                v-for="role in file.roles"
                                :key="role.id"
                                :locked="role.is_super"
                                :locked-label="t('users.role.system')"
                                >{{ role.label }}</RoleTag
                            >
                        </span>
                    </div>
                </div>
                <div class="flex items-center gap-2.5">
                    <BaseButton
                        v-if="file.can.reset_password"
                        variant="ghost"
                        icon="key-round"
                        @click="resetting = true"
                    >
                        {{ t('users.password_reset.action') }}
                    </BaseButton>
                    <BaseButton v-if="canSuspend" variant="secondary" icon="ban" @click="suspending = true">
                        {{ t('users.suspend.action') }}
                    </BaseButton>
                    <BaseButton v-if="canReactivate" icon="rotate-ccw" @click="reactivate">
                        {{ t('users.reactivation.action') }}
                    </BaseButton>
                </div>
            </div>

            <div
                v-if="banner"
                role="status"
                class="mt-6 flex items-start gap-3 rounded-card border px-5 py-4"
                :class="
                    file.status === 'deactivated'
                        ? 'border-border bg-surface-raised'
                        : 'border-danger/40 bg-danger-soft text-text-primary'
                "
            >
                <BaseIcon
                    :name="file.status === 'deactivated' ? 'circle-x' : 'ban'"
                    :size="18"
                    :class="file.status === 'deactivated' ? 'text-text-muted' : 'text-danger'"
                />
                <div class="flex flex-col gap-1">
                    <p class="text-sm font-semibold">{{ banner.title }}</p>
                    <p class="text-[13px] text-text-muted">{{ banner.detail }}</p>
                    <p v-if="banner.comment" class="text-[13px] text-text-muted italic">« {{ banner.comment }} »</p>
                </div>
            </div>

            <p
                v-if="refusal"
                role="alert"
                class="mt-6 flex items-center gap-2 rounded-card bg-danger-soft px-5 py-3 text-[13px] text-danger"
            >
                <BaseIcon name="triangle-alert" :size="16" />{{ tr(refusal) }}
            </p>

            <TabsBar :label="t('users.file.tabs')" :tabs="tabs" class="mt-6" />
        </template>

        <div :class="aside ? 'grid items-start gap-6 xl:grid-cols-[minmax(0,1fr)_340px]' : ''">
            <div class="flex min-w-0 flex-col gap-6"><slot /></div>

            <aside v-if="aside" class="flex flex-col gap-5 rounded-card bg-surface p-6">
                <section class="flex flex-col gap-3">
                    <h2 class="text-xs font-semibold tracking-[1px] text-text-muted uppercase">
                        {{ t('users.file.security') }}
                    </h2>
                    <p class="flex items-center justify-between gap-4 text-[13px]">
                        <span class="text-text-muted">{{ t('users.file.mfa') }}</span>
                        <BaseBadge :variant="file.mfa_enabled ? 'success' : 'neutral'" dot>{{
                            file.mfa_enabled ? t('users.file.mfa_enabled') : t('users.file.mfa_disabled')
                        }}</BaseBadge>
                    </p>
                    <p v-if="file.password_age_days !== null" class="flex justify-between gap-4 text-[13px]">
                        <span class="text-text-muted">{{ t('users.file.password') }}</span>
                        <span class="text-right font-medium">{{
                            t('users.file.password_age', { days: file.password_age_days })
                        }}</span>
                    </p>
                    <p class="flex justify-between gap-4 text-[13px]">
                        <span class="text-text-muted">{{ t('users.file.last_login') }}</span>
                        <span class="text-right font-medium">{{
                            lastSeen(file.last_login_at, t('users.user.never'))
                        }}</span>
                    </p>
                    <button
                        v-if="canResetMfa"
                        type="button"
                        class="self-start text-[13px] font-medium text-danger hover:underline"
                        @click="resettingMfa = true"
                    >
                        {{ t('users.two_factor_reset.action') }}
                    </button>
                    <div v-if="file.account" class="flex flex-col items-start gap-2 pt-1">
                        <button
                            type="button"
                            class="text-[13px] font-semibold text-accent-text hover:underline"
                            @click="file.mfa_enabled ? (managingMfa = true) : (enablingMfa = true)"
                        >
                            {{ file.mfa_enabled ? t('users.file.manage_mfa') : t('users.file.enable_mfa') }}
                        </button>
                        <button
                            type="button"
                            class="text-[13px] font-semibold text-accent-text hover:underline"
                            @click="changingPassword = true"
                        >
                            {{ t('users.file.change_password') }}
                        </button>
                    </div>
                </section>
                <section class="flex flex-col gap-3 border-t border-border pt-5">
                    <h2 class="text-xs font-semibold tracking-[1px] text-text-muted uppercase">
                        {{ t('users.file.active_sessions', { count: file.sessions.length }) }}
                    </h2>
                    <p v-if="file.sessions.length === 0" class="text-[13px] text-text-muted">
                        {{ t('users.sessions.none') }}
                    </p>
                    <div v-for="session in file.sessions" :key="`${session.kind}-${session.id}`" class="flex gap-3">
                        <span
                            class="flex size-9 shrink-0 items-center justify-center rounded-control bg-surface-raised"
                        >
                            <BaseIcon :name="session.kind === 'mobile' ? 'smartphone' : 'laptop'" :size="16" />
                        </span>
                        <span class="flex min-w-0 flex-1 flex-col">
                            <span class="truncate text-[13px] font-medium">{{ tr(session.device) }}</span>
                            <span class="truncate text-xs text-text-muted">{{ sessionLine(session) }}</span>
                        </span>
                        <span v-if="activeNow(session)" class="text-xs font-medium text-success">{{
                            t('users.sessions.current')
                        }}</span>
                    </div>
                    <button
                        v-if="file.can.update && file.sessions.some((session) => !file.account || !session.current)"
                        type="button"
                        class="self-start text-[13px] font-medium text-danger hover:underline"
                        @click="signOutAll"
                    >
                        {{ t('users.sessions.sign_out_all') }}
                    </button>
                </section>
                <section class="flex flex-col gap-3 border-t border-border pt-5">
                    <h2 class="text-xs font-semibold tracking-[1px] text-text-muted uppercase">
                        {{ t('users.file.teams') }}
                    </h2>
                    <span v-if="file.team" class="flex flex-wrap gap-1.5">
                        <span class="rounded-full bg-surface-raised px-3 py-1 text-xs font-medium">{{
                            file.team.lead ? t('users.file.team_chip_lead', { team: file.team.name }) : file.team.name
                        }}</span>
                    </span>
                    <p v-else class="text-[13px] text-text-muted">{{ t('users.file.no_team') }}</p>
                </section>
            </aside>
        </div>

        <SuspendDialog v-if="file.suspension" v-model:open="suspending" :file="file" />
        <ResetPasswordDialog v-if="file.can.reset_password" v-model:open="resetting" :file="file" />
        <ResetTwoFactorDialog v-if="canResetMfa" v-model:open="resettingMfa" :file="file" />
        <AvatarDialog v-if="file.can.update" v-model:open="changingPhoto" :file="file" />
        <template v-if="file.account">
            <TwoFactorEnableDialog v-model:open="enablingMfa" />
            <TwoFactorManageDialog v-model:open="managingMfa" :required-by="file.two_factor_required_by" />
            <ChangePasswordDialog v-model:open="changingPassword" />
        </template>
        <IssuedPasswordsDialog />
        <ConfirmAction v-model="confirm" />
        <slot name="dialogs" />
    </ShellLayout>
</template>
