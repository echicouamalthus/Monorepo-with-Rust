<script setup lang="ts">
/**
 * `GET /admin/users/invitations` (S27) : onglet « Invitations » de Utilisateurs. Recherche par
 * adresse, filtre de statut (en attente et expirées par défaut), Renvoyer (nouveau lien, 7 jours)
 * et Révoquer (confirmation « Révoquer une invitation »). La colonne Équipe attend U4 (D-042).
 */
import { router } from '@inertiajs/vue3';
import { computed, ref, watch } from 'vue';

import type { InvitationRow, PropsOf } from '@contracts';
import {
    BaseBadge,
    BaseButton,
    BaseIcon,
    BaseSelect,
    EmptyState,
    RoleTag,
    SearchField,
    TableCard,
    tableClasses as c,
} from '@app/ui';

import ConfirmAction from '../../../../core/ui/components/ConfirmAction.vue';
import type { ConfirmRequest } from '../../../../core/ui/components/confirm';
import Pagination from '../../../../core/ui/components/Pagination.vue';
import { useLocale, useTranslate } from '../../../../core/ui/composables/useLocale';
import ShellLayout from '../../../../core/ui/layouts/ShellLayout.vue';
import InviteDialog from '../../components/InviteDialog.vue';
import IssuedPasswordsDialog from '../../components/IssuedPasswordsDialog.vue';
import { shortDate } from '../../file';
import { invitationLabel, invitationVariant } from '../../status';

const props = defineProps<PropsOf<'users/invitations/index'>>();

const { t, tr } = useTranslate();
const { locale } = useLocale();
const query = ref(props.search ?? '');
const status = ref(props.status);
const statusChoices = computed(() => props.status_options.map((option) => ({ ...option, label: tr(option.label) })));
const filtered = computed(() => Boolean(props.search) || props.status !== 'open');
const confirm = ref<ConfirmRequest | null>(null);
const inviting = ref(false);
const resending = ref<number | null>(null);

const subtitle = computed(() =>
    [
        props.counts.pending === 1
            ? t('users.invitation.pending_one')
            : t('users.invitation.pending_many', { count: props.counts.pending }),
        props.counts.expired === 1
            ? t('users.invitation.expired_one')
            : t('users.invitation.expired_many', { count: props.counts.expired }),
        t('users.invitation.validity', { days: props.ttl_days }),
    ].join(' · '),
);

let timer: ReturnType<typeof setTimeout> | undefined;
watch(query, () => {
    clearTimeout(timer);
    timer = setTimeout(applyFilters, 300);
});
watch(status, applyFilters);

function applyFilters() {
    router.get(
        '/admin/users/invitations',
        {
            ...(query.value ? { search: query.value } : {}),
            ...(status.value !== 'open' ? { status: status.value } : {}),
        },
        { preserveState: true, replace: true },
    );
}

function reset() {
    query.value = '';
    status.value = 'open';
}

/** « 22/12/2026 · dans 2 j », « hier »… ; en rouge une fois passée. */
function expiry(row: InvitationRow): string {
    const days = Math.round((new Date(row.expires_at).getTime() - Date.now()) / 86_400_000);
    const relative = new Intl.RelativeTimeFormat(locale.value, { numeric: 'auto', style: 'narrow' }).format(
        days,
        'day',
    );
    return `${shortDate(row.expires_at, locale.value)} · ${relative}`;
}

function resend(row: InvitationRow) {
    resending.value = row.id;
    router.post(
        `/admin/users/invitations/${row.id}/renewal`,
        {},
        { preserveScroll: true, onFinish: () => (resending.value = null) },
    );
}

function revoke(row: InvitationRow) {
    confirm.value = {
        title: t('users.invitation.revoke_title', { email: row.email }),
        description: t('users.invitation.revoke_description'),
        confirmLabel: t('users.invitation.revoke'),
        icon: 'x',
        href: `/admin/users/invitations/${row.id}`,
        method: 'delete',
    };
}
</script>

<template>
    <ShellLayout :title="t('users.user.list_title')" :description="subtitle" :tab-counts="tab_counts">
        <template #actions>
            <BaseButton icon="user-plus" @click="inviting = true">{{ t('users.invite.action') }}</BaseButton>
        </template>

        <TableCard>
            <template #filters>
                <form class="w-full max-w-sm flex-1" role="search" @submit.prevent="applyFilters">
                    <SearchField
                        id="search"
                        v-model="query"
                        :label="t('users.invitation.search_placeholder')"
                        :placeholder="t('users.invitation.search_placeholder')"
                    />
                </form>
                <div class="w-[220px]">
                    <BaseSelect
                        id="status"
                        v-model="status"
                        :options="statusChoices"
                        :aria-label="t('users.filter.status')"
                    />
                </div>
            </template>

            <EmptyState
                v-if="invitations.data.length === 0"
                :title="filtered ? t('users.invitation.no_match') : t('users.invitation.empty')"
                :description="filtered ? t('users.user.no_match_hint') : undefined"
                :icon="filtered ? 'search-x' : 'mail'"
            >
                <BaseButton v-if="filtered" variant="ghost" size="sm" @click="reset">{{
                    t('core.common.reset')
                }}</BaseButton>
            </EmptyState>
            <table v-else :class="c.table">
                <thead>
                    <tr>
                        <th :class="c.head">{{ t('users.invitation.invitee') }}</th>
                        <th :class="c.head">{{ t('users.user.roles') }}</th>
                        <th :class="c.head">{{ t('users.invitation.sent') }}</th>
                        <th :class="c.head">{{ t('users.invitation.expires') }}</th>
                        <th :class="c.head">{{ t('users.user.status') }}</th>
                        <th :class="c.head"><span class="sr-only">{{ t('core.common.actions') }}</span></th>
                    </tr>
                </thead>
                <tbody>
                    <tr v-for="row in invitations.data" :key="row.id" :class="c.row">
                        <td :class="c.cell">
                            <span class="flex items-center gap-3">
                                <span
                                    class="flex size-9 shrink-0 items-center justify-center rounded-full bg-surface-raised text-text-muted"
                                >
                                    <BaseIcon name="mail" :size="16" />
                                </span>
                                <span class="flex min-w-0 flex-col">
                                    <span class="truncate text-sm font-medium">{{ row.email }}</span>
                                    <span v-if="row.invited_by" class="truncate text-xs text-text-muted">
                                        {{ t('users.invitation.by', { name: row.invited_by }) }}
                                    </span>
                                </span>
                            </span>
                        </td>
                        <td :class="c.cell">
                            <span class="flex flex-wrap gap-1.5">
                                <RoleTag
                                    v-for="role in row.roles"
                                    :key="role.id"
                                    :locked="role.is_super"
                                    :locked-label="t('users.role.system')"
                                >
                                    {{ role.label }}
                                </RoleTag>
                            </span>
                        </td>
                        <td :class="[c.cell, 'whitespace-nowrap']">{{ shortDate(row.sent_at, locale) }}</td>
                        <td :class="[c.cell, 'whitespace-nowrap', row.status === 'expired' ? 'text-danger' : '']">
                            {{ row.status === 'pending' || row.status === 'expired' ? expiry(row) : '—' }}
                        </td>
                        <td :class="c.cell">
                            <BaseBadge :variant="invitationVariant[row.status]">{{
                                t(invitationLabel[row.status])
                            }}</BaseBadge>
                        </td>
                        <td :class="c.actions">
                            <span class="flex justify-end gap-2">
                                <BaseButton
                                    v-if="row.can_resend"
                                    variant="ghost"
                                    size="sm"
                                    icon="send"
                                    :loading="resending === row.id"
                                    @click="resend(row)"
                                >
                                    {{ t('users.invitation.resend') }}
                                </BaseButton>
                                <BaseButton
                                    v-if="row.can_revoke"
                                    variant="ghost"
                                    size="sm"
                                    icon="x"
                                    class="text-danger"
                                    @click="revoke(row)"
                                >
                                    {{ t('users.invitation.revoke') }}
                                </BaseButton>
                            </span>
                        </td>
                    </tr>
                </tbody>
            </table>

            <template #footer>
                <div class="flex w-full flex-wrap items-center justify-between gap-4">
                    <p class="text-xs text-text-muted">
                        {{ t('users.invitation.footer', { count: invitations.total, days: ttl_days }) }}
                    </p>
                    <Pagination :page="invitations" />
                </div>
            </template>
        </TableCard>

        <ConfirmAction v-model="confirm" />
        <InviteDialog
            v-model:open="inviting"
            :roles="roles"
            :ttl-days="ttl_days"
            :phone-prefix="phone_prefix"
            :teams="teams"
        />
        <IssuedPasswordsDialog />
    </ShellLayout>
</template>
