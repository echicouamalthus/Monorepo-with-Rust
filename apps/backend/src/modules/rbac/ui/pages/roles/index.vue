<script setup lang="ts">
/**
 * `GET /admin/roles` (S40) : recherche, type, barre des permissions, dernière modification et
 * menu ⋯ par ligne, pagination du serveur (la recherche et le type repartent de la page 1).
 * « Nouveau rôle » (M40) et « Dupliquer » (M41) sont des fenêtres. « Demandes d'accès · N » mène
 * à S43 pour qui gère les rôles.
 */
import { Link, router } from '@inertiajs/vue3';
import { computed, ref, watch } from 'vue';

import type { PropsOf, RoleSummary } from '@contracts';
import {
    ActionMenu,
    ActionMenuItem,
    BaseButton,
    BaseIcon,
    BaseSelect,
    SearchField,
    TableCard,
    tableClasses as c,
} from '@app/ui';

import ConfirmAction from '../../../../core/ui/components/ConfirmAction.vue';
import type { ConfirmRequest } from '../../../../core/ui/components/confirm';
import Pagination from '../../../../core/ui/components/Pagination.vue';
import { useLocale, useTranslate } from '../../../../core/ui/composables/useLocale';
import ShellLayout from '../../../../core/ui/layouts/ShellLayout.vue';
import DuplicateRoleDialog from '../../components/DuplicateRoleDialog.vue';
import NewRoleDialog from '../../components/NewRoleDialog.vue';
import { useRoleDeletion } from '../../deletion';
import { shortDate } from '../../format';

const props = defineProps<PropsOf<'rbac/roles/index'>>();

const { t } = useTranslate();
const { locale } = useLocale();
const confirm = ref<ConfirmRequest | null>(null);
const deletion = useRoleDeletion();
const creating = ref(false);
const duplicating = ref<RoleSummary | null>(null);
const duplicateOpen = computed({
    get: () => duplicating.value !== null,
    set: (value: boolean) => {
        if (!value) duplicating.value = null;
    },
});

const query = ref(props.search ?? '');
const type = ref(props.kind ?? 'all');
// statiques: autorisé — les trois types d'un rôle (D-089) sont un choix fixe du filtre, pas une liste métier.
const types = computed(() => [
    { value: 'all', label: t('rbac.list.type_all') },
    { value: 'system', label: t('rbac.list.type_system') },
    { value: 'custom', label: t('rbac.list.type_custom') },
]);
const system = computed(() => props.all.filter((role) => role.is_system).length);
const subtitle = computed(() =>
    [
        props.all.length === 1 ? t('rbac.list.count_one') : t('rbac.list.count', { count: props.all.length }),
        t('rbac.list.count_system', { count: system.value }),
        t('rbac.list.count_custom', { count: props.all.length - system.value }),
        t('rbac.list.catalog', { count: props.catalog_size }),
    ].join(' · '),
);
const shown = computed(() => props.roles.data);

function applyFilters() {
    router.get(
        '/admin/roles',
        {
            ...(query.value.trim() ? { search: query.value.trim() } : {}),
            ...(type.value !== 'all' ? { kind: type.value } : {}),
        },
        { preserveState: true, preserveScroll: true, replace: true },
    );
}
let timer: ReturnType<typeof setTimeout> | undefined;
watch(query, () => {
    clearTimeout(timer);
    timer = setTimeout(applyFilters, 300);
});
watch(type, applyFilters);

const share = (role: RoleSummary) =>
    props.catalog_size ? Math.round((role.permissions.length / props.catalog_size) * 100) : 0;
function modified(role: RoleSummary): string {
    if (role.is_system) return t('rbac.list.system_role');
    const date = role.updated_at ? shortDate(role.updated_at, locale.value) : '';
    return [date, role.updated_by].filter(Boolean).join(' · ');
}

function remove(role: RoleSummary) {
    confirm.value = deletion(role);
}
</script>

<template>
    <ShellLayout :title="t('rbac.list.title')" :description="subtitle">
        <template #actions>
            <BaseButton v-if="can_manage" icon="shield-plus" @click="creating = true">{{
                t('rbac.new.action')
            }}</BaseButton>
        </template>

        <div class="mb-6 flex flex-wrap items-center gap-2.5">
            <div class="min-w-64 flex-1">
                <SearchField
                    id="role-search"
                    v-model="query"
                    :label="t('rbac.list.search')"
                    :placeholder="t('rbac.list.search')"
                    shortcut="Ctrl K"
                />
            </div>
            <div class="w-48">
                <BaseSelect id="role-type" v-model="type" :options="types" :aria-label="t('rbac.list.type')" />
            </div>
            <BaseButton variant="secondary" icon="git-compare-arrows" href="/admin/roles/compare">{{
                t('rbac.compare.action')
            }}</BaseButton>
            <BaseButton
                v-if="pending_access_requests !== null"
                variant="secondary"
                icon="inbox"
                href="/admin/roles/access-requests"
                >{{ t('rbac.access.entry', { count: pending_access_requests }) }}</BaseButton
            >
        </div>

        <TableCard>
            <table :class="c.table">
                <thead>
                    <tr>
                        <th :class="c.head">{{ t('rbac.list.role') }}</th>
                        <th :class="c.head">{{ t('rbac.list.type') }}</th>
                        <th :class="c.head">{{ t('rbac.list.users') }}</th>
                        <th :class="c.head">{{ t('rbac.list.permissions') }}</th>
                        <th :class="c.head">{{ t('rbac.list.modified') }}</th>
                        <th :class="c.head"><span class="sr-only">{{ t('core.common.actions') }}</span></th>
                    </tr>
                </thead>
                <tbody>
                    <tr v-for="role in shown" :key="role.id" :class="c.row">
                        <td :class="c.cell">
                            <Link :href="`/admin/roles/${role.id}/edit`" class="flex flex-col gap-0.5">
                                <span class="flex items-center gap-2 text-sm font-semibold">
                                    <BaseIcon
                                        v-if="role.is_system"
                                        name="lock"
                                        :size="14"
                                        class="text-text-muted"
                                        :aria-label="t('rbac.list.type_system')"
                                    />
                                    {{ role.label }}
                                </span>
                                <span v-if="role.description" class="text-xs text-text-muted">{{
                                    role.description
                                }}</span>
                            </Link>
                        </td>
                        <td :class="c.cell">
                            {{ role.is_system ? t('rbac.list.type_system') : t('rbac.list.type_custom_one') }}
                        </td>
                        <td :class="c.cell">
                            <span class="inline-flex items-center gap-2 whitespace-nowrap">
                                <span
                                    class="flex size-7 items-center justify-center rounded-full bg-surface-raised text-text-muted"
                                >
                                    <BaseIcon name="users" :size="14" />
                                </span>
                                {{
                                    role.users_count === 1
                                        ? t('rbac.list.users_count_one')
                                        : t('rbac.list.users_count', { count: role.users_count })
                                }}
                            </span>
                        </td>
                        <td :class="c.cell">
                            <span class="flex items-center gap-2.5">
                                <span class="h-1.5 w-28 overflow-hidden rounded-pill bg-surface-raised">
                                    <span
                                        class="block h-full rounded-pill"
                                        :class="role.is_super ? 'bg-text-primary' : 'bg-accent'"
                                        :style="{ width: `${share(role)}%` }"
                                    />
                                </span>
                                <span class="text-xs font-semibold whitespace-nowrap"
                                    >{{ role.permissions.length }} / {{ catalog_size }}</span
                                >
                            </span>
                        </td>
                        <td :class="c.cell" class="text-xs text-text-muted">{{ modified(role) }}</td>
                        <td :class="c.actions">
                            <ActionMenu :label="t('rbac.list.row_actions', { label: role.label })">
                                <ActionMenuItem :href="`/admin/roles/${role.id}/edit`" icon="pencil">
                                    {{ role.is_super || !can_manage ? t('rbac.list.open') : t('core.common.edit') }}
                                </ActionMenuItem>
                                <ActionMenuItem
                                    v-if="can_manage && !role.is_super"
                                    icon="copy"
                                    @select="duplicating = role"
                                >
                                    {{ t('rbac.duplicate.action') }}
                                </ActionMenuItem>
                                <ActionMenuItem :href="`/admin/roles/compare?a=${role.id}`" icon="git-compare-arrows">
                                    {{ t('rbac.compare.short') }}
                                </ActionMenuItem>
                                <ActionMenuItem
                                    v-if="can_manage && !role.is_system && role.users_count === 0"
                                    icon="trash-2"
                                    danger
                                    @select="remove(role)"
                                >
                                    {{ t('core.common.delete') }}
                                </ActionMenuItem>
                            </ActionMenu>
                        </td>
                    </tr>
                    <tr v-if="shown.length === 0">
                        <td colspan="6" class="px-2 py-10 text-center text-sm text-text-muted">
                            {{ t('rbac.list.empty') }}
                        </td>
                    </tr>
                </tbody>
            </table>

            <template #footer>
                <Pagination
                    :page="roles"
                    :summary="
                        roles.total === 1
                            ? t('rbac.list.range_one', { from: roles.from, to: roles.to })
                            : t('rbac.list.range', { from: roles.from, to: roles.to, total: roles.total })
                    "
                />
            </template>
        </TableCard>

        <NewRoleDialog v-model:open="creating" :roles="all" />
        <DuplicateRoleDialog v-model:open="duplicateOpen" :role="duplicating" />
        <ConfirmAction v-model="confirm" />
    </ShellLayout>
</template>
