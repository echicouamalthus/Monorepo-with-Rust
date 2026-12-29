<script setup lang="ts">
/**
 * `GET /admin/users` (S20, maquette « Pages/Users · Liste ») : chiffres d'en-tête, quatre
 * indicateurs, filtre actif, carte de liste (recherche, rôle, équipe, statut, Importer S26),
 * sélection et actions groupées M29 (rôle, suspendre, désactiver), menu ⋯. Ce qui n'a pas
 * encore de données (équipes, double authentification) est affiché et annonce « Bientôt » (D-116).
 * Menu ⋯ (M20, « Menu d'une ligne ») : fiche, rôles, M23 et M21 s'ouvrent sur la fiche
 * (`?action=`), M91 sur place. États : « Liste vide » (ce qui ne correspond pas, Réinitialiser les
 * filtres) et « Chargement » (indicateurs et lignes fantômes pendant une recherche ou un filtre).
 */
import { Link, router, usePage } from '@inertiajs/vue3';
import { computed, onBeforeUnmount, onMounted, ref, watch } from 'vue';

import type { PropsOf, UserRow } from '@contracts';
import {
    ActionMenu,
    ActionMenuItem,
    ActionMenuSeparator,
    BaseBadge,
    BaseButton,
    BaseCheckbox,
    BaseIcon,
    BaseIconButton,
    BaseTooltip,
    EmptyState,
    FilterMultiSelect,
    KpiCard,
    RoleTag,
    SearchField,
    SkeletonKpi,
    SkeletonRow,
    TableCard,
    UserCell,
    tableClasses as c,
} from '@app/ui';

import ConfirmAction from '../../../../core/ui/components/ConfirmAction.vue';
import type { ConfirmRequest } from '../../../../core/ui/components/confirm';
import Pagination from '../../../../core/ui/components/Pagination.vue';
import { useLastSeen } from '../../../../core/ui/composables/useLastSeen';
import { useLocale, useTranslate } from '../../../../core/ui/composables/useLocale';
import { useCan } from '../../../../core/ui/composables/useShared';
import { useSoon } from '../../../../core/ui/composables/useSoon';
import ShellLayout from '../../../../core/ui/layouts/ShellLayout.vue';
import BulkDeactivateDialog from '../../components/BulkDeactivateDialog.vue';
import BulkRoleDialog from '../../components/BulkRoleDialog.vue';
import BulkSuspendDialog from '../../components/BulkSuspendDialog.vue';
import BulkTeamDialog from '../../components/BulkTeamDialog.vue';
import ImpersonateDialog from '../../components/ImpersonateDialog.vue';
import ImportDialog from '../../components/ImportDialog.vue';
import InviteDialog from '../../components/InviteDialog.vue';
import IssuedPasswordsDialog from '../../components/IssuedPasswordsDialog.vue';
import { statusLabel, statusVariant } from '../../status';

const props = defineProps<PropsOf<'users/users/index'>>();

const { t, tr } = useTranslate();
const { locale } = useLocale();
const listOf = (names: string[]) => new Intl.ListFormat(locale.value, { type: 'conjunction' }).format(names);
const soon = useSoon();
const lastSeen = useLastSeen();
const query = ref(props.search ?? '');
const selectedRoles = ref<string[]>([...props.selected_roles]);
const selectedStatuses = ref<string[]>([...props.selected_statuses]);
const selectedTeams = ref<string[]>([...props.selected_teams]);
type Choice = { value: string; label: string; count: number };
const translated = (options: Choice[]) => options.map((option) => ({ ...option, label: tr(option.label) }));
const roleChoices = computed(() => translated(props.role_options));
const statusChoices = computed(() => translated(props.status_options));
const teamChoices = computed(() => translated(props.team_options));
const labelsOf = (choices: Choice[], values: string[]) =>
    choices.filter((option) => values.includes(option.value)).map((option) => option.label);
/** Texte d'un déclencheur : « Tous les … », le choix unique ou « N … ». */
function summary(choices: Choice[], values: string[], all: string, many: string) {
    const names = labelsOf(choices, values);
    if (names.length === 0) return t(all);
    return names.length === 1 ? names[0] : t(many, { count: names.length });
}
const roleSummary = computed(() =>
    summary(roleChoices.value, selectedRoles.value, 'users.filter.all_roles', 'users.filter.roles_many'),
);
const statusSummary = computed(() =>
    summary(statusChoices.value, selectedStatuses.value, 'users.filter.all_statuses', 'users.filter.statuses_many'),
);
const teamSummary = computed(() =>
    summary(teamChoices.value, selectedTeams.value, 'users.filter.all_teams', 'users.filter.teams_many'),
);
const filtered = computed(
    () =>
        Boolean(props.search) ||
        props.selected_roles.length > 0 ||
        props.selected_statuses.length > 0 ||
        props.selected_teams.length > 0,
);

/** « Liste vide » : ce qui ne correspond pas, avec la recherche et les statuts choisis. */
const emptyText = computed(() => {
    if (props.selected_roles.length > 0 || props.selected_teams.length > 0) return t('users.empty.filters');
    const statuses = labelsOf(statusChoices.value, props.selected_statuses);
    const search = props.search ?? '';
    if (search && statuses.length === 1) return t('users.empty.search_status', { search, status: statuses[0] });
    if (search && statuses.length > 1)
        return t('users.empty.search_statuses', { search, statuses: statuses.join(', ') });
    if (search) return t('users.empty.search', { search });
    if (statuses.length === 1) return t('users.empty.status', { status: statuses[0] });
    if (statuses.length > 1) return t('users.empty.statuses', { statuses: statuses.join(', ') });
    return t('users.empty.filters');
});

/** « Chargement » : une visite de la liste qui dure plus de 200 ms montre les fantômes. */
const loading = ref(false);
let loadingTimer: ReturnType<typeof setTimeout> | undefined;
const stopListening: (() => void)[] = [];
onMounted(() => {
    stopListening.push(
        router.on('start', (event) => {
            const { visit } = event.detail;
            if (visit.method !== 'get' || visit.url.pathname !== '/admin/users') return;
            clearTimeout(loadingTimer);
            loadingTimer = setTimeout(() => (loading.value = true), 200);
        }),
        router.on('finish', () => {
            clearTimeout(loadingTimer);
            loading.value = false;
        }),
    );
});
onBeforeUnmount(() => {
    clearTimeout(loadingTimer);
    stopListening.forEach((stop) => stop());
});

const plural = (count: number, one: string, many: string) => t(count === 1 ? one : many, { count });
const subtitle = computed(() =>
    [
        plural(props.stats.accounts, 'users.user.accounts_one', 'users.user.accounts_many'),
        plural(props.stats.roles, 'users.user.roles_one', 'users.user.roles_many'),
        plural(props.stats.teams, 'users.user.teams_one', 'users.user.teams_many'),
    ].join(' · '),
);

/** Les filtres posés par un indicateur ou un menu (« Filtre actif », maquette « Liste filtrée »). */
const activeFilters = computed(() => {
    const chips: { key: string; label: string; clear: () => void }[] = [];
    const statuses = labelsOf(statusChoices.value, props.selected_statuses);
    if (statuses.length)
        chips.push({ key: 'status', label: statuses.join(', '), clear: () => (selectedStatuses.value = []) });
    const roles = labelsOf(roleChoices.value, props.selected_roles);
    if (roles.length) chips.push({ key: 'roles', label: roles.join(', '), clear: () => (selectedRoles.value = []) });
    return chips;
});

const confirm = ref<ConfirmRequest | null>(null);
const canInvite = useCan('users.invite');
const inviting = ref(false);
// « Inviter des utilisateurs » de la recherche Ctrl K arrive avec `?invite=1`.
const page = usePage();
watch(
    () => page.url,
    (url) => {
        if (canInvite.value && new URL(url, window.location.origin).searchParams.has('invite')) inviting.value = true;
    },
    { immediate: true },
);
const canImpersonate = useCan('users.impersonate');
const canManageRoles = useCan('rbac.assign');
const canResetPassword = useCan('users.reset_password');
const canSuspend = useCan('users.suspend');
const canImport = useCan('users.import');

const selected = ref<number[]>([]);
const selectedUsers = computed(() => props.users.data.filter((user) => selected.value.includes(user.id)));
const bulkDialog = ref<'role' | 'team' | 'suspend' | 'deactivate' | null>(null);
const bulkOpen = (name: NonNullable<typeof bulkDialog.value>) =>
    computed({
        get: () => bulkDialog.value === name,
        set: (value: boolean) => (bulkDialog.value = value ? name : null),
    });
const roleOpen = bulkOpen('role');
const teamOpen = bulkOpen('team');
const suspendOpen = bulkOpen('suspend');
const deactivateOpen = bulkOpen('deactivate');
const importer = ref<InstanceType<typeof ImportDialog> | null>(null);
watch(
    () => props.users.data,
    () => (selected.value = []),
);
const allSelected = computed<boolean | 'indeterminate'>({
    get: () =>
        selected.value.length === 0
            ? false
            : selected.value.length === props.users.data.length
              ? true
              : 'indeterminate',
    set: (value) => (selected.value = value === true ? props.users.data.map((user) => user.id) : []),
});
function toggle(user: UserRow, value: boolean | 'indeterminate') {
    selected.value = value === true ? [...selected.value, user.id] : selected.value.filter((id) => id !== user.id);
}

let timer: ReturnType<typeof setTimeout> | undefined;
watch(query, () => {
    clearTimeout(timer);
    timer = setTimeout(applyFilters, 300);
});
watch([selectedRoles, selectedStatuses, selectedTeams], applyFilters);

function applyFilters() {
    router.get(
        '/admin/users',
        {
            ...(query.value ? { search: query.value } : {}),
            ...(selectedRoles.value.length ? { roles: selectedRoles.value.join(',') } : {}),
            ...(selectedStatuses.value.length ? { status: selectedStatuses.value.join(',') } : {}),
            ...(selectedTeams.value.length ? { teams: selectedTeams.value.join(',') } : {}),
        },
        { preserveState: true, replace: true },
    );
}

function reset() {
    query.value = '';
    selectedRoles.value = [];
    selectedStatuses.value = [];
    selectedTeams.value = [];
}

const impersonable = (user: UserRow) =>
    canImpersonate.value && user.id !== props.me && !user.roles.some((role) => role.is_super);
// Les mêmes règles que les boutons de la fiche (`FileAbilities`) : un autre compte, actif.
const activeOther = (user: UserRow) => user.id !== props.me && user.status === 'active';

const impersonating = ref<UserRow | null>(null);
const impersonateOpen = computed({
    get: () => impersonating.value !== null,
    set: (value: boolean) => {
        if (!value) impersonating.value = null;
    },
});

function impersonate(user: UserRow) {
    impersonating.value = user;
}

const bulk =
    'inline-flex items-center gap-2 rounded-pill px-3 py-2 text-[13px] font-semibold transition-colors duration-150';
</script>

<template>
    <ShellLayout
        :title="t('users.user.list_title')"
        :description="loading ? t('users.list.loading') : subtitle"
        :tab-counts="tab_counts"
    >
        <template #actions>
            <BaseButton v-if="canInvite" icon="user-plus" @click="inviting = true">{{
                t('users.invite.action')
            }}</BaseButton>
        </template>

        <div v-if="loading" class="mb-6 grid gap-4 sm:grid-cols-2 xl:grid-cols-4">
            <SkeletonKpi v-for="n in 4" :key="n" />
        </div>
        <div v-else class="mb-6 grid gap-4 sm:grid-cols-2 xl:grid-cols-4">
            <KpiCard
                :title="t('users.kpi.active')"
                :value="String(stats.active)"
                :trend="
                    stats.active_this_month > 0
                        ? t('users.kpi.active_trend', { count: stats.active_this_month })
                        : undefined
                "
                href="/admin/users?status=active"
            />
            <KpiCard
                :title="t('users.kpi.pending')"
                :value="String(stats.pending_invitations)"
                :trend="
                    stats.oldest_invitation_days !== null
                        ? plural(
                              stats.oldest_invitation_days,
                              'users.kpi.pending_oldest_one',
                              'users.kpi.pending_oldest_many',
                          )
                        : undefined
                "
                href="/admin/users/invitations"
            />
            <KpiCard
                :title="t('users.kpi.suspended')"
                :value="String(stats.suspended)"
                :trend="
                    stats.suspended_auto > 0
                        ? t('users.kpi.suspended_auto', { count: stats.suspended_auto })
                        : undefined
                "
                href="/admin/users?status=suspended"
            />
            <KpiCard
                :title="t('users.kpi.mfa')"
                :value="String(stats.without_mfa)"
                :trend="t('users.kpi.mfa_deadline')"
                accent
                @select="soon"
            />
        </div>

        <div v-if="activeFilters.length" class="mb-6 flex flex-wrap items-center gap-3 text-[13px]">
            <span class="text-text-muted">{{ t('users.filter.active') }}</span>
            <span
                v-for="chip in activeFilters"
                :key="chip.key"
                class="inline-flex items-center gap-2 rounded-pill bg-surface-raised py-1.5 pr-2 pl-3 font-medium"
            >
                {{ chip.label }}
                <button
                    type="button"
                    class="text-text-muted hover:text-text-primary"
                    :aria-label="t('users.filter.remove', { name: chip.label })"
                    @click="chip.clear()"
                >
                    <BaseIcon name="x" :size="14" />
                </button>
            </span>
            <span class="font-medium">{{
                t('users.filter.results', { count: users.total, total: stats.accounts })
            }}</span>
            <button type="button" class="font-semibold text-accent hover:underline" @click="reset">
                {{ t('users.filter.clear') }}
            </button>
        </div>

        <TableCard>
            <template #filters>
                <form class="min-w-[240px] flex-1" role="search" @submit.prevent="applyFilters">
                    <SearchField
                        id="search"
                        v-model="query"
                        :label="t('users.user.search_placeholder')"
                        :placeholder="t('users.user.search_placeholder')"
                        shortcut="Ctrl K"
                    />
                </form>
                <div class="w-[170px]">
                    <FilterMultiSelect
                        id="roles"
                        v-model="selectedRoles"
                        :summary="roleSummary"
                        :label="t('users.filter.role')"
                        :options="roleChoices"
                        :search-placeholder="t('users.filter.search_role')"
                        :clear-label="t('users.filter.clear_choices')"
                        :apply-label="t('users.filter.apply')"
                        :empty-label="t('users.filter.no_role')"
                    />
                </div>
                <div class="w-[170px]">
                    <FilterMultiSelect
                        id="teams"
                        v-model="selectedTeams"
                        :summary="teamSummary"
                        :label="t('users.filter.team')"
                        :options="teamChoices"
                        :search-placeholder="t('users.filter.search_team')"
                        :clear-label="t('users.filter.clear_choices')"
                        :apply-label="t('users.filter.apply')"
                        :empty-label="t('users.filter.no_team')"
                    />
                </div>
                <div class="w-[170px]">
                    <FilterMultiSelect
                        id="statuses"
                        v-model="selectedStatuses"
                        :summary="statusSummary"
                        :label="t('users.filter.status')"
                        :options="statusChoices"
                        :search-placeholder="t('users.filter.search_status')"
                        :clear-label="t('users.filter.clear_choices')"
                        :apply-label="t('users.filter.apply')"
                        :empty-label="t('users.filter.no_status')"
                    />
                </div>
                <BaseButton v-if="canImport" variant="secondary" icon="upload" @click="importer?.pick()">{{
                    t('users.user.import')
                }}</BaseButton>
            </template>

            <div
                v-if="selected.length"
                class="mb-2 flex flex-wrap items-center gap-2 rounded-md bg-surface-raised py-2 pr-2 pl-4"
                role="toolbar"
                :aria-label="plural(selected.length, 'users.selection.count_one', 'users.selection.count_many')"
            >
                <span class="flex-1 text-[13px] font-semibold">{{
                    plural(selected.length, 'users.selection.count_one', 'users.selection.count_many')
                }}</span>
                <button
                    v-if="canManageRoles"
                    type="button"
                    :class="[bulk, 'hover:bg-surface']"
                    @click="bulkDialog = 'role'"
                >
                    <BaseIcon name="shield-check" :size="16" />{{ t('users.selection.assign_role') }}
                </button>
                <button type="button" :class="[bulk, 'hover:bg-surface']" @click="bulkDialog = 'team'">
                    <BaseIcon name="users" :size="16" />{{ t('users.selection.change_team') }}
                </button>
                <button
                    v-if="canSuspend"
                    type="button"
                    :class="[bulk, 'hover:bg-surface']"
                    @click="bulkDialog = 'suspend'"
                >
                    <BaseIcon name="ban" :size="16" />{{ t('users.selection.suspend') }}
                </button>
                <button
                    v-if="canSuspend"
                    type="button"
                    :class="[bulk, 'text-accent hover:bg-surface']"
                    @click="bulkDialog = 'deactivate'"
                >
                    <BaseIcon name="user-x" :size="16" />{{ t('users.selection.deactivate') }}
                </button>
                <BaseIconButton
                    icon="x"
                    variant="ghost"
                    :label="t('users.selection.clear')"
                    class="ml-2"
                    @click="selected = []"
                />
            </div>

            <div v-if="loading" aria-busy="true">
                <p role="status" class="sr-only">{{ t('users.list.loading') }}</p>
                <SkeletonRow v-for="n in 7" :key="n" selectable />
            </div>
            <EmptyState
                v-else-if="users.data.length === 0"
                :title="filtered ? t('users.empty.title') : t('users.user.empty')"
                :description="filtered ? emptyText : undefined"
                :icon="filtered ? 'search-x' : 'users'"
                class="py-16"
            >
                <BaseButton v-if="filtered" variant="secondary" icon="rotate-ccw" @click="reset">{{
                    t('users.empty.reset')
                }}</BaseButton>
            </EmptyState>
            <table v-else :class="c.table">
                <thead>
                    <tr>
                        <th :class="[c.head, 'w-10']">
                            <BaseCheckbox v-model="allSelected" :aria-label="t('users.selection.all')" />
                        </th>
                        <th :class="c.head">{{ t('users.user.user') }}</th>
                        <th :class="c.head">{{ t('users.user.roles') }}</th>
                        <th :class="c.head">{{ t('users.user.team') }}</th>
                        <th :class="c.head">{{ t('users.user.status') }}</th>
                        <th :class="c.head">{{ t('users.user.last_login') }}</th>
                        <th :class="c.head"><span class="sr-only">{{ t('core.common.actions') }}</span></th>
                    </tr>
                </thead>
                <tbody>
                    <tr
                        v-for="user in users.data"
                        :key="user.id"
                        :class="[c.row, selected.includes(user.id) ? 'bg-surface-raised' : '']"
                    >
                        <td :class="c.cell">
                            <BaseCheckbox
                                :model-value="selected.includes(user.id)"
                                :aria-label="t('users.selection.row', { name: user.name })"
                                @update:model-value="toggle(user, $event)"
                            />
                        </td>
                        <td :class="c.cell">
                            <Link :href="`/admin/users/${user.id}`" class="block rounded-md hover:opacity-80">
                                <UserCell
                                    :name="user.name"
                                    :src="user.avatar_url"
                                    :email="user.email"
                                    :suffix="user.id === me ? t('users.user.you') : undefined"
                                />
                            </Link>
                        </td>
                        <td :class="c.cell">
                            <span class="flex flex-wrap gap-1.5">
                                <RoleTag
                                    v-for="role in user.roles"
                                    :key="role.id"
                                    :locked="role.is_system"
                                    :locked-label="t('users.role.system')"
                                >
                                    {{ role.label }}
                                </RoleTag>
                            </span>
                        </td>
                        <td :class="[c.cell, 'whitespace-nowrap']">
                            <span class="inline-flex items-center gap-1.5">
                                {{ user.team ?? '—' }}
                                <BaseTooltip
                                    v-if="user.other_teams.length"
                                    :label="t('users.user.other_teams', { teams: listOf(user.other_teams) })"
                                >
                                    <span
                                        tabindex="0"
                                        class="rounded-full border border-border bg-surface-raised px-1.5 text-[11px] font-semibold text-text-muted"
                                        >{{ t('users.user.more_teams', { count: user.other_teams.length }) }}</span
                                    >
                                </BaseTooltip>
                            </span>
                        </td>
                        <td :class="c.cell">
                            <BaseBadge :variant="statusVariant[user.status]" dot>{{
                                t(statusLabel[user.status])
                            }}</BaseBadge>
                        </td>
                        <td :class="[c.cell, 'whitespace-nowrap text-text-muted']">
                            {{ lastSeen(user.last_login_at, t('users.user.never')) }}
                        </td>
                        <td :class="c.actions">
                            <ActionMenu :label="t('users.user.row_actions', { name: user.name })">
                                <ActionMenuItem :href="`/admin/users/${user.id}`" icon="user">
                                    {{ t('users.user.open_file') }}
                                </ActionMenuItem>
                                <ActionMenuItem
                                    v-if="canManageRoles"
                                    :href="`/admin/users/${user.id}/roles`"
                                    icon="shield-check"
                                >
                                    {{ t('users.user.edit_roles') }}
                                </ActionMenuItem>
                                <ActionMenuItem
                                    v-if="canResetPassword && activeOther(user)"
                                    :href="`/admin/users/${user.id}?action=reset_password`"
                                    icon="key-round"
                                >
                                    {{ t('users.password_reset.action') }}
                                </ActionMenuItem>
                                <ActionMenuItem
                                    v-if="impersonable(user)"
                                    icon="venetian-mask"
                                    @select="impersonate(user)"
                                >
                                    {{ t('users.user.impersonate') }}
                                </ActionMenuItem>
                                <template v-if="canSuspend && activeOther(user)">
                                    <ActionMenuSeparator />
                                    <ActionMenuItem :href="`/admin/users/${user.id}?action=suspend`" icon="ban" danger>
                                        {{ t('users.suspend.action') }}
                                    </ActionMenuItem>
                                </template>
                            </ActionMenu>
                        </td>
                    </tr>
                </tbody>
            </table>

            <template #footer>
                <Pagination
                    :page="users"
                    :summary="t('users.user.range', { from: users.from, to: users.to, total: users.total })"
                />
            </template>
        </TableCard>

        <ConfirmAction v-model="confirm" />
        <ImpersonateDialog v-model:open="impersonateOpen" :user="impersonating" />
        <InviteDialog
            v-if="canInvite"
            v-model:open="inviting"
            :roles="roles"
            :ttl-days="ttl_days"
            :phone-prefix="phone_prefix"
            :teams="team_options"
        />
        <IssuedPasswordsDialog />
        <ImportDialog v-if="canImport" ref="importer" :ttl-days="ttl_days" :template="import_template" />
        <BulkRoleDialog v-model:open="roleOpen" :users="selectedUsers" :roles="roles" />
        <BulkTeamDialog v-model:open="teamOpen" :users="selectedUsers" :teams="team_options" />
        <BulkSuspendDialog v-model:open="suspendOpen" :users="selectedUsers" :me="me" :options="suspension" />
        <BulkDeactivateDialog
            v-model:open="deactivateOpen"
            :users="selectedUsers"
            :me="me"
            :reasons="departure_reasons"
        />
    </ShellLayout>
</template>
