<script setup lang="ts">
/**
 * `GET /admin/roles/compare?a=…&b=…` (S42) : deux rôles choisis dans l'écran, côte à côte, par
 * ressource : colonnes accordées (lettres) et portée, puis une ligne « Autres droits » par module.
 * Les lignes qui diffèrent sont en rouge pâle ; « Uniquement les différences » masque les autres.
 */
import { router } from '@inertiajs/vue3';
import { computed, ref, watch } from 'vue';

import type { PropsOf, RoleSummary } from '@contracts';
import { BaseBadge, BaseIcon, BaseIconButton, BaseSelect, BaseSwitch, RoleTag } from '@app/ui';

import { useTranslate } from '../../../../core/ui/composables/useLocale';
import ShellLayout from '../../../../core/ui/layouts/ShellLayout.vue';
import { columnLabel, scopeLabel } from '../../../../users/ui/file';
import type { Granted, GroupRows, ResourceRow } from '../../permissions';
import { cellEntries, groupCatalog, rowScope, scopeIcon, toGranted } from '../../permissions';

const props = defineProps<PropsOf<'rbac/roles/compare'>>();

const { t } = useTranslate();
const a = ref(String(props.a ?? ''));
const b = ref(String(props.b ?? ''));
const onlyDifferences = ref(false);
watch([a, b], ([first, second]) => {
    router.get(
        '/admin/roles/compare',
        { a: first, b: second },
        { preserveState: true, preserveScroll: true, replace: true, only: ['a', 'b'] },
    );
});

const options = computed(() =>
    props.roles.map((role) => ({
        value: String(role.id),
        label:
            role.users_count === 1
                ? t('rbac.compare.option_one', { label: role.label })
                : t('rbac.compare.option', { label: role.label, count: role.users_count }),
    })),
);
const find = (id: string) => props.roles.find((role) => String(role.id) === id);
const pair = computed(() => [find(a.value), find(b.value)].filter((role): role is RoleSummary => Boolean(role)));
const grants = computed<Granted[]>(() => pair.value.map((role) => toGranted(role.permissions)));
const groups = computed(() => groupCatalog(props.catalog, props.columns));
const rows = computed(() => groups.value.flatMap((group) => group.resources));
type Line = { key: string; row: ResourceRow; group?: undefined } | { key: string; group: GroupRows; row?: undefined };
const lines = computed<Line[]>(() =>
    groups.value.flatMap((group) => [
        ...group.resources.map((row) => ({ key: row.key, row })),
        ...(group.others.length ? [{ key: `others:${group.label}`, group }] : []),
    ]),
);

function differsOn(names: string[]): boolean {
    if (grants.value.length < 2) return false;
    const [left, right] = grants.value;
    return names.some((name) => left[name] !== right[name]);
}
function differs(line: Line): boolean {
    return line.row
        ? differsOn(cellEntries(line.row).map((entry) => entry.name))
        : differsOn(line.group.others.map((other) => other.entry.name));
}
const differing = computed(() => rows.value.filter((row) => differs({ key: row.key, row })).length);
const shown = computed(() => (onlyDifferences.value ? lines.value.filter(differs) : lines.value));
const subtitle = computed(() =>
    differing.value === 1
        ? t('rbac.compare.summary_one', { total: rows.value.length })
        : t('rbac.compare.summary', { count: differing.value, total: rows.value.length }),
);

const letter = (column: string) =>
    t(columnLabel[column as keyof typeof columnLabel])
        .charAt(0)
        .toLocaleUpperCase();
function othersOf(group: GroupRows, granted: Granted): string[] {
    return group.others.filter((other) => granted[other.entry.name]).map((other) => t(other.entry.label));
}

function swap() {
    [a.value, b.value] = [b.value, a.value];
}
</script>

<template>
    <ShellLayout
        :title="t('rbac.compare.title')"
        :description="subtitle"
        :crumbs="[{ label: t('rbac.compare.title') }]"
    >
        <div class="mb-6 flex flex-wrap items-center gap-3">
            <div class="w-64">
                <BaseSelect id="compare-a" v-model="a" :options="options" :aria-label="t('rbac.compare.first')" />
            </div>
            <BaseIconButton icon="arrow-left-right" :label="t('rbac.compare.swap')" @click="swap" />
            <div class="w-64">
                <BaseSelect id="compare-b" v-model="b" :options="options" :aria-label="t('rbac.compare.second')" />
            </div>
            <label class="ml-auto flex items-center gap-3 text-[13px] text-text-muted">
                {{ t('rbac.compare.only_differences') }}
                <BaseSwitch v-model="onlyDifferences" :label="t('rbac.compare.only_differences')" />
            </label>
        </div>

        <section class="flex flex-col gap-4 rounded-card bg-surface p-6">
            <div class="overflow-x-auto">
                <table class="w-full min-w-[900px] text-left text-[13px]">
                    <thead>
                        <tr class="text-xs text-text-muted">
                            <th class="px-3 py-2.5 font-medium">{{ t('users.grid.resource') }}</th>
                            <th v-for="role in pair" :key="role.id" class="px-3 py-2.5">
                                <RoleTag>{{ role.label }}</RoleTag>
                            </th>
                        </tr>
                    </thead>
                    <tbody>
                        <tr
                            v-for="line in shown"
                            :key="line.key"
                            class="border-b border-border last:border-b-0"
                            :class="differs(line) ? 'bg-danger-soft' : ''"
                        >
                            <td class="px-3 py-3">
                                <span v-if="line.row" class="flex flex-wrap items-center gap-2">
                                    <span class="text-sm font-semibold">{{ t(line.row.label) }}</span>
                                    <BaseBadge v-if="differs(line)" variant="accent">{{
                                        t('rbac.compare.different')
                                    }}</BaseBadge>
                                </span>
                                <span v-else class="flex flex-wrap items-center gap-2">
                                    <span class="flex flex-col gap-0.5">
                                        <span class="text-sm font-semibold">{{ t('users.grid.others') }}</span>
                                        <span class="text-xs text-text-muted">{{ t(line.group.label) }}</span>
                                    </span>
                                    <BaseBadge v-if="differs(line)" variant="accent">{{
                                        t('rbac.compare.different')
                                    }}</BaseBadge>
                                </span>
                            </td>
                            <td v-for="(role, index) in pair" :key="role.id" class="px-3 py-3">
                                <span v-if="line.row" class="flex flex-wrap items-center gap-3">
                                    <span class="flex gap-1">
                                        <span
                                            v-for="(cell, column) in line.row.cells"
                                            :key="column"
                                            class="flex size-7 items-center justify-center rounded-md text-[11px] font-semibold"
                                            :class="
                                                cell && grants[index][cell.name]
                                                    ? 'bg-accent text-on-accent'
                                                    : cell
                                                      ? 'border border-border text-text-muted'
                                                      : 'border border-dashed border-border text-text-muted/50'
                                            "
                                            :title="`${t(columnLabel[columns[column]])} : ${
                                                cell
                                                    ? grants[index][cell.name]
                                                        ? t('users.grid.granted')
                                                        : t('users.grid.denied')
                                                    : t('users.grid.not_applicable')
                                            }`"
                                            >{{ letter(columns[column]) }}</span
                                        >
                                    </span>
                                    <span class="flex items-center gap-1.5 text-xs whitespace-nowrap">
                                        <BaseIcon
                                            :name="scopeIcon[rowScope(line.row, grants[index]) ?? 'none']"
                                            :size="14"
                                            :class="
                                                rowScope(line.row, grants[index]) === 'all'
                                                    ? 'text-accent-text'
                                                    : 'text-text-muted'
                                            "
                                        />
                                        {{ t(scopeLabel[rowScope(line.row, grants[index]) ?? 'none']) }}
                                    </span>
                                </span>
                                <span
                                    v-else-if="othersOf(line.group, grants[index]).length"
                                    class="text-xs text-text-primary"
                                    >{{ othersOf(line.group, grants[index]).join(' · ') }}</span
                                >
                                <span v-else class="flex items-center gap-1.5 text-[13px] text-text-muted">
                                    <BaseIcon :name="scopeIcon.none" :size="14" />
                                    {{ t('rbac.compare.no_other') }}
                                </span>
                            </td>
                        </tr>
                        <tr v-if="shown.length === 0">
                            <td :colspan="pair.length + 1" class="px-3 py-10 text-center text-sm text-text-muted">
                                {{ t('rbac.compare.no_difference') }}
                            </td>
                        </tr>
                    </tbody>
                </table>
            </div>
            <p class="flex flex-wrap gap-x-5 gap-y-1 text-xs text-text-muted">
                <span v-for="column in columns" :key="column">
                    <strong class="mr-1 font-semibold text-text-primary">{{ letter(column) }}</strong
                    >{{ t(columnLabel[column]) }}
                </span>
            </p>
        </section>
    </ShellLayout>
</template>
