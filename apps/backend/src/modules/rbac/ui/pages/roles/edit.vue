<script setup lang="ts">
/**
 * `GET /admin/roles/{id}/edit` (S41) : nom, description, droits par module et portée par
 * ressource (icône et teinte du Scope Select), section « Autres droits » par module, panneau
 * « En clair », titulaires. Les changements attendent « Enregistrer » dans la
 * barre d'enregistrement. En lecture seule sans `rbac.manage` et pour l'Administrateur (D-089).
 */
import { Link, useForm } from '@inertiajs/vue3';
import { computed, ref, watch } from 'vue';

import type { PropsOf, Scope } from '@contracts';
import {
    BaseAvatar,
    BaseButton,
    BaseCheckbox,
    BaseIcon,
    BaseInput,
    BaseSelect,
    BaseSwitch,
    BaseTextarea,
    PageHeader,
    RoleTag,
    SaveBar,
    SettingRow,
} from '@app/ui';

import ConfirmAction from '../../../../core/ui/components/ConfirmAction.vue';
import type { ConfirmRequest } from '../../../../core/ui/components/confirm';
import { useLocale, useTranslate } from '../../../../core/ui/composables/useLocale';
import { showToast } from '../../../../core/ui/composables/useSoon';
import ShellLayout from '../../../../core/ui/layouts/ShellLayout.vue';
import { columnLabel, scopeLabel } from '../../../../users/ui/file';
import CopyFromRoleDialog from '../../components/CopyFromRoleDialog.vue';
import DuplicateRoleDialog from '../../components/DuplicateRoleDialog.vue';
import { useRoleDeletion } from '../../deletion';
import RoleClearText from '../../components/RoleClearText.vue';
import { shortDate } from '../../format';
import type { Granted, ResourceRow } from '../../permissions';
import {
    admittedScopes,
    changes,
    groupCatalog,
    groupState,
    rowScope,
    scopeIcon,
    setRowScope,
    toGranted,
    toggle,
    toggleGroup,
    toPermissions,
} from '../../permissions';

const props = defineProps<PropsOf<'rbac/roles/edit'>>();

const { t, tr } = useTranslate();
const { locale } = useLocale();
const groups = computed(() => groupCatalog(props.catalog, props.columns));
const readonly = computed(() => !props.can.update);

const initial = computed(() => toGranted(props.role.permissions));
const granted = ref<Granted>({ ...initial.value });
const form = useForm({
    label: props.role.label,
    description: props.role.description ?? '',
    requires_two_factor: props.role.requires_two_factor,
});
watch(
    () => props.role,
    (role) => {
        granted.value = toGranted(role.permissions);
        form.defaults({
            label: role.label,
            description: role.description ?? '',
            requires_two_factor: role.requires_two_factor,
        });
        form.reset();
    },
);

const changedPermissions = computed(() => changes(initial.value, granted.value));
const changedFields = computed(
    () =>
        (form.label !== props.role.label ? 1 : 0) +
        (form.description !== (props.role.description ?? '') ? 1 : 0) +
        (form.requires_two_factor !== props.role.requires_two_factor ? 1 : 0),
);
const pending = computed(() => changedPermissions.value + changedFields.value);
const pendingText = computed(() => {
    if (changedFields.value === 0) {
        return pending.value === 1
            ? t('rbac.editor.pending_permissions_one')
            : t('rbac.editor.pending_permissions', { count: pending.value });
    }
    return pending.value === 1 ? t('rbac.editor.pending_one') : t('rbac.editor.pending', { count: pending.value });
});
const errors = computed(() => form.errors as Record<string, string | undefined>);

function save() {
    form.transform((data) => ({ ...data, permissions: toPermissions(granted.value, props.catalog) })).put(
        `/admin/roles/${props.role.id}`,
        { preserveScroll: true },
    );
}
function cancel() {
    granted.value = { ...initial.value };
    form.reset();
    form.clearErrors();
}

const count = computed(() => Object.keys(granted.value).length);
const meta = computed(() => {
    const parts = [
        props.role.users_count === 1
            ? t('rbac.list.users_count_one')
            : t('rbac.list.users_count', { count: props.role.users_count }),
        count.value === 1
            ? t('rbac.editor.permissions_of_one', { total: props.catalog.length })
            : t('rbac.editor.permissions_of', { count: count.value, total: props.catalog.length }),
    ];
    if (props.role.updated_at) {
        const date = shortDate(props.role.updated_at, locale.value);
        parts.push(
            props.role.updated_by
                ? t('rbac.editor.modified_by', { date, name: props.role.updated_by })
                : t('rbac.editor.modified', { date }),
        );
    }
    return parts.join(' · ');
});

function scopeOptions(row: ResourceRow) {
    return admittedScopes(row, granted.value).map((scope) => ({
        value: scope,
        label: t(scopeLabel[scope]),
        icon: scopeIcon[scope],
        tone: scope === 'all' ? ('accent' as const) : undefined,
    }));
}
function changeScope(row: ResourceRow, scope: string | undefined) {
    if (scope) granted.value = setRowScope(row, granted.value, scope as Scope);
}

const copying = ref(false);
const duplicating = ref(false);
const confirm = ref<ConfirmRequest | null>(null);
const deletion = useRoleDeletion();
function remove() {
    if (!props.can.delete) {
        showToast({ title: tr(props.can.delete_refusal ?? 'rbac.role.cannot_manage'), variant: 'danger' });
        return;
    }
    confirm.value = deletion(props.role);
}
const others = computed(() => props.role.users_count - props.members.length);
</script>

<template>
    <ShellLayout :title="role.label" :crumbs="[{ label: role.label }]">
        <template #header>
            <PageHeader :title="role.label" :subtitle="meta">
                <template #badge>
                    <RoleTag :locked="role.is_system" :locked-label="t('rbac.list.type_system')">
                        {{ role.is_system ? t('rbac.list.type_system') : t('rbac.list.type_custom_one') }}
                    </RoleTag>
                </template>
                <template #actions>
                    <div class="flex flex-wrap gap-2.5">
                        <BaseButton
                            v-if="can.manage && !role.is_super"
                            variant="secondary"
                            icon="copy"
                            @click="duplicating = true"
                            >{{ t('rbac.duplicate.action') }}</BaseButton
                        >
                        <BaseButton
                            variant="secondary"
                            icon="git-compare-arrows"
                            :href="`/admin/roles/compare?a=${role.id}`"
                            >{{ t('rbac.compare.short') }}</BaseButton
                        >
                        <BaseButton
                            v-if="can.manage && !role.is_system"
                            variant="secondary"
                            icon="trash-2"
                            @click="remove"
                            >{{ t('core.common.delete') }}</BaseButton
                        >
                    </div>
                </template>
            </PageHeader>
        </template>

        <div class="grid items-start gap-4 xl:grid-cols-[minmax(0,1fr)_360px]">
            <div class="flex flex-col gap-4 pb-24">
                <section class="flex flex-col gap-4 rounded-card bg-surface p-6">
                    <div class="grid gap-4 md:grid-cols-[300px_minmax(0,1fr)]">
                        <BaseInput
                            id="role-label"
                            v-model="form.label"
                            :label="t('rbac.editor.name')"
                            :hint="role.is_system ? t('rbac.editor.name_locked') : t('rbac.editor.name_hint')"
                            :error="tr(errors.label)"
                            :disabled="readonly || role.is_system"
                            required
                        />
                        <BaseTextarea
                            id="role-description"
                            v-model="form.description"
                            :label="t('rbac.editor.description')"
                            :error="tr(errors.description)"
                            :disabled="readonly"
                            :rows="2"
                        />
                    </div>
                    <SettingRow
                        id="role-two-factor"
                        :label="t('rbac.editor.two_factor')"
                        :hint="t('rbac.editor.two_factor_hint')"
                    >
                        <BaseSwitch
                            id="role-two-factor-switch"
                            v-model="form.requires_two_factor"
                            :label="t('rbac.editor.two_factor')"
                            :disabled="readonly"
                        />
                    </SettingRow>
                </section>

                <section class="flex flex-col gap-4 rounded-card bg-surface p-6">
                    <div class="flex flex-wrap items-start justify-between gap-4">
                        <div class="flex flex-col gap-1">
                            <h2 class="text-lg font-semibold">{{ t('rbac.editor.permissions') }}</h2>
                            <p class="text-[13px] text-text-muted">
                                {{ readonly ? t('rbac.editor.readonly_hint') : t('rbac.editor.permissions_hint') }}
                            </p>
                        </div>
                        <BaseButton
                            v-if="!readonly && sources.length"
                            variant="secondary"
                            icon="copy"
                            @click="copying = true"
                            >{{ t('rbac.copy.action') }}</BaseButton
                        >
                    </div>
                    <p v-if="errors.permissions" role="alert" class="text-xs text-danger">
                        {{ tr(errors.permissions) }}
                    </p>
                    <div class="overflow-x-auto">
                        <table class="w-full min-w-[720px] text-left text-[13px]">
                            <thead>
                                <tr class="border-b border-border text-xs text-text-muted">
                                    <th class="py-2.5 pr-2 font-medium">{{ t('users.grid.resource') }}</th>
                                    <th
                                        v-for="column in columns"
                                        :key="column"
                                        class="w-14 px-1 py-2.5 text-center font-medium"
                                    >
                                        {{ t(columnLabel[column]) }}
                                    </th>
                                    <th class="w-40 py-2.5 pl-2 text-right font-medium">{{ t('users.grid.scope') }}</th>
                                </tr>
                            </thead>
                            <tbody v-for="group in groups" :key="group.label">
                                <tr>
                                    <td :colspan="columns.length + 2" class="pt-5 pb-2">
                                        <span class="flex items-center gap-3">
                                            <BaseCheckbox
                                                :model-value="groupState(group, granted)"
                                                :disabled="readonly"
                                                :aria-label="t('rbac.editor.group_all', { group: t(group.label) })"
                                                @update:model-value="granted = toggleGroup(group, granted)"
                                            />
                                            <span class="text-xs font-semibold tracking-wider uppercase">{{
                                                t(group.label)
                                            }}</span>
                                            <span class="text-[11px] text-text-muted">{{
                                                group.resources.length === 1
                                                    ? t('users.grid_group.resources_one')
                                                    : t('users.grid_group.resources_many', {
                                                          count: group.resources.length,
                                                      })
                                            }}</span>
                                        </span>
                                    </td>
                                </tr>
                                <template v-for="row in group.resources" :key="row.key">
                                    <tr class="border-b border-border">
                                        <td class="py-3 pr-2">
                                            <span class="flex flex-col">
                                                <span class="text-sm font-semibold">{{ t(row.label) }}</span>
                                                <span class="text-xs text-text-muted">{{ t(row.hint) }}</span>
                                            </span>
                                        </td>
                                        <td
                                            v-for="(cell, column) in row.cells"
                                            :key="column"
                                            class="px-1 py-3 text-center"
                                        >
                                            <BaseCheckbox
                                                v-if="cell"
                                                :model-value="Boolean(granted[cell.name])"
                                                :disabled="readonly"
                                                :aria-label="`${t(row.label)} · ${t(columnLabel[columns[column]])}`"
                                                @update:model-value="
                                                    (on) => (granted = toggle(row, granted, cell, on === true))
                                                "
                                            />
                                            <span v-else class="text-text-muted" :title="t('users.grid.not_applicable')"
                                                >—</span
                                            >
                                        </td>
                                        <td class="py-3 pl-2">
                                            <div class="ml-auto w-40">
                                                <BaseSelect
                                                    v-if="rowScope(row, granted)"
                                                    :id="`scope-${row.key}`"
                                                    :model-value="rowScope(row, granted) ?? undefined"
                                                    :options="scopeOptions(row)"
                                                    :aria-label="t('rbac.editor.scope_of', { resource: t(row.label) })"
                                                    :disabled="readonly || scopeOptions(row).length < 2"
                                                    @update:model-value="(scope) => changeScope(row, scope)"
                                                />
                                                <span
                                                    v-else
                                                    class="flex h-11 items-center gap-2 rounded-control border border-border px-3.5 text-sm text-text-muted"
                                                >
                                                    <BaseIcon :name="scopeIcon.none" :size="16" />
                                                    <span class="flex-1">{{ t('users.scope.none') }}</span>
                                                    <BaseIcon name="chevron-down" :size="16" />
                                                </span>
                                            </div>
                                        </td>
                                    </tr>
                                </template>
                                <tr v-if="group.others.length" class="border-b border-border">
                                    <td :colspan="columns.length + 2" class="px-2 pt-3 pb-4">
                                        <p class="mb-3 flex flex-wrap items-baseline gap-x-2.5 gap-y-1 text-[11px]">
                                            <span class="font-bold tracking-wider text-text-muted uppercase">{{
                                                t('users.grid.others')
                                            }}</span>
                                            <span class="font-medium text-neutral-strong">{{
                                                t('rbac.editor.others_hint')
                                            }}</span>
                                        </p>
                                        <div class="grid gap-x-4 gap-y-3 sm:grid-cols-2 lg:grid-cols-3">
                                            <div
                                                v-for="other in group.others"
                                                :key="other.entry.name"
                                                class="rounded-control bg-surface-raised px-3 py-2"
                                            >
                                                <BaseCheckbox
                                                    :model-value="Boolean(granted[other.entry.name])"
                                                    :label="t(other.entry.label)"
                                                    :description="t(other.row.label)"
                                                    :disabled="readonly"
                                                    @update:model-value="
                                                        (on) =>
                                                            (granted = toggle(
                                                                other.row,
                                                                granted,
                                                                other.entry,
                                                                on === true,
                                                            ))
                                                    "
                                                />
                                            </div>
                                        </div>
                                    </td>
                                </tr>
                            </tbody>
                        </table>
                    </div>
                </section>
            </div>

            <aside class="flex flex-col gap-4">
                <RoleClearText :groups="groups" :granted="granted" :columns="columns" :everything="role.is_super" />
                <section class="flex flex-col gap-4 rounded-card bg-surface p-6">
                    <div class="flex items-center justify-between gap-4">
                        <h2 class="text-lg font-semibold">
                            {{
                                role.users_count === 1
                                    ? t('rbac.list.users_count_one')
                                    : t('rbac.list.users_count', { count: role.users_count })
                            }}
                        </h2>
                        <Link
                            v-if="role.users_count"
                            :href="`/admin/users?roles=${role.id}`"
                            class="text-[13px] font-semibold text-accent-text"
                            >{{ t('rbac.editor.manage_users') }}</Link
                        >
                    </div>
                    <ul v-if="members.length" class="flex flex-col gap-3">
                        <li v-for="member in members" :key="member.id">
                            <Link :href="`/admin/users/${member.id}`" class="flex items-center gap-3">
                                <BaseAvatar :name="member.name" :src="member.avatar_url" />
                                <span class="flex min-w-0 flex-col">
                                    <span class="truncate text-sm font-semibold">{{ member.name }}</span>
                                    <span class="truncate text-xs text-text-muted">{{ member.email }}</span>
                                </span>
                            </Link>
                        </li>
                    </ul>
                    <p v-else class="text-[13px] text-text-muted">{{ t('rbac.editor.no_users') }}</p>
                    <p v-if="others > 0" class="text-xs text-text-muted">
                        {{ others === 1 ? t('rbac.editor.others_one') : t('rbac.editor.others', { count: others }) }}
                    </p>
                </section>
            </aside>
        </div>

        <SaveBar
            :visible="!readonly && pending > 0"
            :message="pendingText"
            :save-label="t('core.common.save')"
            :cancel-label="t('core.common.cancel')"
            :processing="form.processing"
            @save="save"
            @cancel="cancel"
        />
        <CopyFromRoleDialog
            v-model:open="copying"
            :label="role.label"
            :sources="sources"
            :granted="granted"
            :groups="groups"
            :columns="columns"
            @apply="(next) => (granted = next)"
        />
        <DuplicateRoleDialog v-model:open="duplicating" :role="role" />
        <ConfirmAction v-model="confirm" />
    </ShellLayout>
</template>
