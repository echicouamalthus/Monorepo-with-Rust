<script setup lang="ts">
/**
 * `GET /admin/users/{id}/roles` (S28 · Rôles et permissions) : rôles attribués, ajout (M24),
 * retrait (M25), grille des permissions effectives en lecture seule (D-111), fidèle à la maquette.
 */
import { computed, ref } from 'vue';

import type { AssignedRole, GridCell, GridGroup, GridResource, PropsOf } from '@contracts';
import { BaseButton, BaseIcon, BaseIconButton, PermissionState, RoleTag } from '@app/ui';

import ConfirmAction from '../../../../core/ui/components/ConfirmAction.vue';
import type { ConfirmRequest } from '../../../../core/ui/components/confirm';
import { useLocale, useTranslate } from '../../../../core/ui/composables/useLocale';
import AddRolesDialog from '../../components/AddRolesDialog.vue';
import UserFileLayout from '../../components/UserFileLayout.vue';
import { columnLabel, longDate, scopeIcon, scopeLabel } from '../../file';

const props = defineProps<PropsOf<'users/users/roles'>>();

const { t, tr } = useTranslate();
const { locale } = useLocale();
const confirm = ref<ConfirmRequest | null>(null);
const adding = ref(false);
// Les droits que la personne tient déjà de ses rôles.
const held = computed(() => [...new Set(props.assigned.flatMap((role) => role.capabilities))]);

// Le rôle par défaut de l'équipe (maquette jusqu'à U4) : il se retire depuis l'équipe.
const inherited = (assigned: AssignedRole) => props.file.team?.inherited_role === assigned.label;

function assignedLine(assigned: AssignedRole): string | null {
    if (!assigned.assigned_at) return null;
    const line = assignedBy(assigned);
    return inherited(assigned) && props.file.team
        ? t('users.roles.inherited_from', { line, team: props.file.team.name })
        : line;
}

function assignedBy(assigned: AssignedRole): string {
    const date = longDate(assigned.assigned_at ?? '', locale.value);
    return assigned.assigned_by
        ? t('users.roles.assigned_on_by', { date, name: assigned.assigned_by })
        : t('users.roles.assigned_on', { date });
}

// M25 : les droits qu'aucun autre de ses rôles n'accorde sont perdus.
function remove(assigned: AssignedRole) {
    const others = new Set(
        props.assigned.filter((role) => role.id !== assigned.id).flatMap((role) => role.capabilities),
    );
    const lost = assigned.capabilities.filter((name) => !others.has(name)).length;
    const name = props.file.first_name;
    const detail = assigned.description?.replace(/\.$/, '') ?? null;
    const loss =
        lost === 0
            ? t('users.roles.remove_loss_none', { name })
            : detail
              ? t(lost === 1 ? 'users.roles.remove_loss_detail_one' : 'users.roles.remove_loss_detail', {
                    name,
                    count: lost,
                    detail,
                })
              : t(lost === 1 ? 'users.roles.remove_loss_one' : 'users.roles.remove_loss', { name, count: lost });
    confirm.value = {
        title: t('users.roles.remove_title', { role: assigned.label, name }),
        description: `${loss} ${t('users.roles.remove_audit')}`,
        confirmLabel: t('users.roles.remove_confirm'),
        icon: 'shield-minus',
        badgeIcon: 'shield-minus',
        href: `/admin/users/${props.file.id}/roles/${assigned.id}`,
    };
}

// La grille reprend celle de l'éditeur de rôle (Pages/Users · Fiche) avec les icônes
// d'Atoms/Permission State à la place des cases : tout est en lecture seule (modifiable
// depuis les rôles).
const subtitle = computed(() =>
    props.assigned.length
        ? t('users.grid.subtitle', { roles: props.assigned.map((role) => role.label).join(' + ') })
        : t('users.grid.subtitle_none'),
);

type State = 'granted' | 'partial' | 'denied' | 'none';

function groupState(group: GridGroup): State {
    const marks = group.resources.flatMap((resource) => [
        ...resource.cells.filter((cell) => cell.granted !== null).map((cell) => cell.granted === true),
        ...resource.others.map((other) => other.granted),
    ]);
    const on = marks.filter(Boolean).length;
    if (on === 0) return 'denied';
    return on === marks.length ? 'granted' : 'partial';
}

function groupLabel(group: GridGroup): string {
    const state = groupState(group);
    const key = {
        granted: 'users.grid.group_all',
        partial: 'users.grid.group_some',
        denied: 'users.grid.group_none',
        none: 'users.grid.group_none',
    }[state];
    return t(key, { group: tr(group.label) });
}

function groupOthers(group: GridGroup) {
    return group.resources.flatMap((resource) =>
        resource.others.map((other) => ({ ...other, resource: resource.label })),
    );
}

function cellState(cell: GridCell): State {
    if (cell.granted === null) return 'none';
    return cell.granted ? 'granted' : 'denied';
}

function cellLabel(resource: GridResource, cell: GridCell): string {
    const state =
        cell.granted === null
            ? t('users.grid.not_applicable')
            : cell.granted
              ? t('users.grid.granted')
              : t('users.grid.denied');
    return `${tr(resource.label)} · ${t(columnLabel[cell.action])} : ${state}`;
}

// Teintes de Molecules/Scope Select : « Aucune » sans fond, « Tout » en rouge doux.
const scopeTone: Record<string, string> = {
    none: 'text-text-muted',
    own: 'bg-surface-raised text-text-primary',
    team: 'bg-surface-raised text-text-primary',
    all: 'bg-accent-soft text-text-primary',
};

function resourcesCount(count: number): string {
    return count === 1 ? t('users.grid_group.resources_one') : t('users.grid_group.resources_many', { count });
}
</script>

<template>
    <UserFileLayout :file="file">
        <section class="flex flex-col gap-4 rounded-card bg-surface p-6">
            <div class="flex flex-wrap items-start justify-between gap-4">
                <div class="flex flex-col gap-1">
                    <h2 class="text-xl font-semibold">{{ t('users.roles.title') }}</h2>
                    <p class="text-[13px] text-text-muted">{{ t('users.roles.subtitle') }}</p>
                </div>
                <BaseButton
                    v-if="file.can.assign_roles && role_options.length"
                    variant="ghost"
                    icon="plus"
                    @click="adding = true"
                >
                    {{ t('users.roles.add') }}
                </BaseButton>
            </div>
            <p v-if="assigned.length === 0" class="text-[13px] text-text-muted">{{ t('users.roles.none') }}</p>
            <ul v-else class="flex flex-col">
                <li
                    v-for="item in assigned"
                    :key="item.id"
                    class="grid grid-cols-[160px_1fr_auto] items-center gap-4 border-t border-border py-4 first:border-t-0"
                >
                    <span
                        ><RoleTag :locked="item.is_super" :locked-label="t('users.role.system')">{{
                            item.label
                        }}</RoleTag></span
                    >
                    <span class="flex min-w-0 flex-col gap-0.5">
                        <span class="text-[13px]">{{ item.description ?? t('users.roles.no_description') }}</span>
                        <span v-if="assignedLine(item)" class="text-xs text-text-muted">{{ assignedLine(item) }}</span>
                    </span>
                    <span
                        v-if="inherited(item)"
                        class="inline-flex items-center gap-1.5 rounded-full bg-surface-raised px-2.5 py-1.5 text-xs font-medium text-text-muted"
                    >
                        <BaseIcon name="lock" :size="12" />{{ t('users.roles.inherited') }}
                    </span>
                    <BaseIconButton
                        v-else-if="file.can.assign_roles"
                        icon="x"
                        variant="ghost"
                        size="sm"
                        :label="t('users.roles.remove_label', { role: item.label })"
                        @click="remove(item)"
                    />
                </li>
            </ul>
        </section>

        <section class="flex flex-col gap-1 rounded-card bg-surface p-6">
            <div class="flex flex-col gap-1 pb-4">
                <h2 class="text-xl font-semibold">{{ t('users.grid.title') }}</h2>
                <p class="text-[13px] text-text-muted">{{ subtitle }}</p>
            </div>
            <div class="overflow-x-auto">
                <table class="w-full min-w-180 text-left text-[13px]">
                    <thead>
                        <tr class="border-b border-border text-xs text-text-muted">
                            <th class="px-2 py-2.5 font-medium">{{ t('users.grid.resource') }}</th>
                            <th
                                v-for="column in grid.columns"
                                :key="column"
                                class="w-19 py-2.5 text-center font-medium"
                            >
                                {{ t(columnLabel[column]) }}
                            </th>
                            <th class="w-37.5 px-2 py-2.5 text-right font-medium">{{ t('users.grid.scope') }}</th>
                        </tr>
                    </thead>
                    <tbody v-for="group in grid.groups" :key="group.label">
                        <tr>
                            <td :colspan="grid.columns.length + 2" class="px-2 pt-3.5 pb-2">
                                <span class="flex items-center gap-2.5">
                                    <PermissionState :state="groupState(group)" :label="groupLabel(group)" />
                                    <span class="text-[11px] font-bold tracking-[0.8px] text-text-muted uppercase">{{
                                        tr(group.label)
                                    }}</span>
                                    <span class="text-[11px] font-medium text-neutral-strong">{{
                                        resourcesCount(group.resources.length)
                                    }}</span>
                                </span>
                            </td>
                        </tr>
                        <tr v-for="resource in group.resources" :key="resource.label" class="border-b border-border">
                            <td class="px-2 py-3">
                                <span class="flex flex-col gap-0.5">
                                    <span class="text-sm font-semibold">{{ tr(resource.label) }}</span>
                                    <span class="text-xs text-text-muted">{{ tr(resource.hint) }}</span>
                                </span>
                            </td>
                            <td v-for="cell in resource.cells" :key="cell.action" class="py-3 text-center">
                                <PermissionState
                                    class="align-middle"
                                    :state="cellState(cell)"
                                    :label="cellLabel(resource, cell)"
                                />
                            </td>
                            <td class="px-2 py-3">
                                <span
                                    class="ml-auto flex w-34 items-center gap-2 rounded-full border border-border py-1.75 pr-2.5 pl-3 text-xs font-semibold"
                                    :class="scopeTone[resource.scope] ?? scopeTone.none"
                                >
                                    <BaseIcon
                                        :name="scopeIcon[resource.scope] ?? scopeIcon.none"
                                        :size="14"
                                        :class="resource.scope === 'all' ? 'text-accent-text' : ''"
                                    />
                                    <span class="flex-1">{{
                                        t(scopeLabel[resource.scope] ?? 'users.scope.none')
                                    }}</span>
                                    <BaseIcon name="chevron-down" :size="14" class="text-text-muted" />
                                </span>
                            </td>
                        </tr>
                        <tr v-if="groupOthers(group).length" class="border-b border-border">
                            <td :colspan="grid.columns.length + 2" class="px-2 pt-3 pb-4">
                                <p class="mb-3 flex flex-wrap items-baseline gap-x-2.5 gap-y-1 text-[11px]">
                                    <span class="font-bold tracking-[0.8px] text-text-muted uppercase">{{
                                        t('users.grid.others')
                                    }}</span>
                                    <span class="font-medium text-neutral-strong">{{
                                        t('users.grid.others_hint')
                                    }}</span>
                                </p>
                                <ul class="grid gap-x-4 gap-y-3 sm:grid-cols-2 lg:grid-cols-3">
                                    <li
                                        v-for="other in groupOthers(group)"
                                        :key="other.label"
                                        class="flex items-center gap-2.5 rounded-control bg-surface-raised px-3 py-2"
                                    >
                                        <PermissionState
                                            :state="other.granted ? 'granted' : 'denied'"
                                            :label="other.granted ? t('users.grid.granted') : t('users.grid.denied')"
                                        />
                                        <span class="flex min-w-0 flex-col gap-px">
                                            <span class="text-[13px] font-semibold">{{ tr(other.label) }}</span>
                                            <span class="text-[11px] text-text-muted">{{ tr(other.resource) }}</span>
                                        </span>
                                    </li>
                                </ul>
                            </td>
                        </tr>
                    </tbody>
                </table>
            </div>
        </section>

        <template #dialogs>
            <AddRolesDialog
                v-model:open="adding"
                :file="file"
                :options="role_options"
                :held="held"
                :labels="capability_labels"
            />
            <ConfirmAction v-model="confirm" />
        </template>
    </UserFileLayout>
</template>
