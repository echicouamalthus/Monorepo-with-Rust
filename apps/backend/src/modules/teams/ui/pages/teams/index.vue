<script setup lang="ts">
/**
 * `GET /admin/teams` (S30, maquette « Pages/Users · Équipes ») : les équipes en grille ou en
 * liste (le choix est gardé par le navigateur), « Nouvelle équipe » (M30) et la carte « Créer une
 * équipe ». Après M30, la nouvelle équipe est encadrée et le toast E30 dit qui a reçu son rôle.
 */
import { Link, router } from '@inertiajs/vue3';
import { computed, onMounted, ref, watch } from 'vue';

import type { PropsOf, TeamCard } from '@contracts';
import {
    BaseAvatar,
    BaseButton,
    BaseIcon,
    BaseSvg,
    EmptyState,
    RoleTag,
    TableCard,
    ViewSwitch,
    tableClasses as c,
} from '@app/ui';

import { useTranslate } from '../../../../core/ui/composables/useLocale';
import ShellLayout from '../../../../core/ui/layouts/ShellLayout.vue';
import TeamFormDialog from '../../components/TeamFormDialog.vue';

const props = defineProps<PropsOf<'teams/teams/index'>>();

const { t } = useTranslate();
const STORAGE_KEY = 'teams.view';
const view = ref(props.views[0]?.value ?? 'grid');
onMounted(() => {
    const saved = window.localStorage.getItem(STORAGE_KEY);
    if (saved && props.views.some((option) => option.value === saved)) view.value = saved;
});
watch(view, (value) => window.localStorage.setItem(STORAGE_KEY, value));
const viewOptions = computed(() => props.views.map((option) => ({ ...option, label: t(option.label) })));

const creating = ref(false);

const plural = (count: number, one: string, many: string) => t(count === 1 ? one : many, { count });
/** « 7 équipes · 48 membres » */
const totals = computed(() =>
    [
        plural(props.teams.length, 'teams.list.teams_one', 'teams.list.teams_many'),
        plural(props.members, 'teams.list.members_one', 'teams.list.members_many'),
    ].join(' · '),
);
const subtitle = computed(() => `${totals.value} · ${t('teams.list.inheritance')}`);
const memberCount = (team: TeamCard) => plural(team.members, 'teams.list.members_one', 'teams.list.members_many');
const open = (team: TeamCard) => router.visit(team.url);
</script>

<template>
    <ShellLayout :title="t('teams.list.title')" :description="subtitle" :tab-counts="tab_counts">
        <template #actions>
            <ViewSwitch v-model="view" :label="t('teams.view.label')" :options="viewOptions" />
            <BaseButton v-if="can.create" icon="plus" @click="creating = true">{{ t('teams.list.new') }}</BaseButton>
        </template>

        <EmptyState
            v-if="teams.length === 0 && !can.create"
            icon="users"
            :title="t('teams.list.empty')"
            :description="t('teams.list.empty_hint')"
        />

        <div v-else-if="view === 'grid'" class="grid grid-cols-1 gap-4 md:grid-cols-2 xl:grid-cols-3">
            <Link
                v-for="team in teams"
                :key="team.id"
                :href="team.url"
                class="flex flex-col gap-[18px] rounded-card border bg-surface p-[22px] transition-colors duration-150 hover:border-text-muted"
                :class="team.id === created ? 'border-accent' : 'border-transparent'"
            >
                <div class="flex items-center gap-3">
                    <span class="flex size-10 shrink-0 items-center justify-center rounded-control bg-surface-raised">
                        <BaseSvg :svg="team.icon.svg" :size="18" />
                    </span>
                    <span class="flex min-w-0 flex-1 flex-col">
                        <span class="truncate text-base font-semibold">{{ team.name }}</span>
                        <span class="text-xs text-text-muted">{{ memberCount(team) }}</span>
                    </span>
                    <BaseIcon name="arrow-up-right" :size="18" class="text-text-muted" />
                </div>
                <p class="min-h-5 text-[13px] text-text-muted">{{ team.description }}</p>
                <div class="flex flex-col gap-2">
                    <span class="text-[11px] font-semibold tracking-[0.4px] text-text-muted">{{
                        t('teams.list.default_role')
                    }}</span>
                    <span v-if="team.default_role" class="flex">
                        <RoleTag :locked="team.default_role.is_system" :locked-label="t('teams.list.system_role')">
                            {{ team.default_role.label }}
                        </RoleTag>
                    </span>
                    <span v-else class="text-[13px] text-text-muted">{{ t('teams.list.no_role') }}</span>
                </div>
                <div class="mt-auto flex items-center justify-between gap-3">
                    <span class="flex items-center">
                        <BaseAvatar
                            v-for="(face, index) in team.faces"
                            :key="index"
                            :name="face.name"
                            :src="face.avatar_url"
                            size="sm"
                            class="ring-2 ring-surface"
                            :class="index > 0 ? '-ml-2' : ''"
                        />
                        <span
                            v-if="team.members > team.faces.length"
                            class="-ml-2 flex size-8 items-center justify-center rounded-full bg-surface-raised text-[11px] font-semibold ring-2 ring-surface"
                            >+{{ team.members - team.faces.length }}</span
                        >
                    </span>
                    <span v-if="team.lead" class="truncate text-xs text-text-muted">{{
                        t('teams.list.lead', { name: team.lead })
                    }}</span>
                </div>
            </Link>
            <button
                v-if="can.create"
                type="button"
                class="flex min-h-[220px] flex-col items-center justify-center gap-2 rounded-card border-2 border-dashed border-border p-[22px] text-center transition-colors duration-150 hover:border-text-muted"
                @click="creating = true"
            >
                <span class="flex size-10 items-center justify-center rounded-full bg-surface-raised">
                    <BaseIcon name="plus" :size="18" />
                </span>
                <span class="text-sm font-semibold">{{ t('teams.form.create_title') }}</span>
                <span class="text-xs text-text-muted">{{ t('teams.list.create_hint') }}</span>
            </button>
        </div>

        <TableCard v-else>
            <table :class="c.table">
                <thead>
                    <tr>
                        <th :class="c.head">{{ t('teams.list.team') }}</th>
                        <th :class="c.head">{{ t('teams.list.members') }}</th>
                        <th :class="c.head">{{ t('teams.list.lead_column') }}</th>
                        <th :class="c.head">{{ t('teams.list.default_role_column') }}</th>
                        <th :class="c.head"><span class="sr-only">{{ t('core.common.actions') }}</span></th>
                    </tr>
                </thead>
                <tbody>
                    <tr
                        v-for="team in teams"
                        :key="team.id"
                        :class="[c.row, team.id === created ? 'bg-accent-soft' : '']"
                        class="cursor-pointer hover:bg-surface-raised"
                        @click="open(team)"
                    >
                        <td :class="c.cell">
                            <span class="flex items-center gap-3">
                                <span
                                    class="flex size-9 shrink-0 items-center justify-center rounded-control bg-surface-raised"
                                >
                                    <BaseSvg :svg="team.icon.svg" :size="16" />
                                </span>
                                <span class="flex min-w-0 flex-col gap-0.5">
                                    <Link :href="team.url" class="truncate text-sm font-semibold" @click.stop>{{
                                        team.name
                                    }}</Link>
                                    <span class="truncate text-xs text-text-muted">{{ team.description }}</span>
                                </span>
                            </span>
                        </td>
                        <td :class="c.cell" class="whitespace-nowrap">{{ memberCount(team) }}</td>
                        <td :class="c.cell">{{ team.lead ?? '—' }}</td>
                        <td :class="c.cell">
                            <RoleTag
                                v-if="team.default_role"
                                :locked="team.default_role.is_system"
                                :locked-label="t('teams.list.system_role')"
                            >
                                {{ team.default_role.label }}
                            </RoleTag>
                            <span v-else class="text-text-muted">—</span>
                        </td>
                        <td :class="c.actions">
                            <BaseIcon name="arrow-up-right" :size="16" class="text-text-muted" />
                        </td>
                    </tr>
                    <tr v-if="teams.length === 0">
                        <td colspan="5" class="px-2 py-10 text-center text-sm text-text-muted">
                            {{ t('teams.list.empty') }}
                        </td>
                    </tr>
                </tbody>
            </table>
            <template #footer>
                <p class="text-xs text-text-muted">{{ totals }}. {{ t('teams.list.row_hint') }}</p>
            </template>
        </TableCard>

        <TeamFormDialog v-model:open="creating" :options="form" />
    </ShellLayout>
</template>
