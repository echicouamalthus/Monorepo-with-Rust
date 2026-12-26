<script setup lang="ts">
/**
 * `GET /admin/teams/{id}` (S31, maquette « Équipe · Finance ») : en-tête, membres avec leur place
 * dans l'équipe, leurs rôles personnels et leur statut, carte du rôle par défaut et activité
 * récente. « Modifier » ouvre M31, « Ajouter des membres » M32, l'icône d'une ligne M33 (le
 * responsable ne se retire pas, RG-24), « Supprimer l'équipe » M34 (nom recopié, RG-11).
 */
import { Link, usePage } from '@inertiajs/vue3';
import { computed, ref } from 'vue';

import type { PropsOf, TeamActivity, TeamMemberRow } from '@contracts';
import {
    BaseAvatar,
    BaseBadge,
    BaseButton,
    BaseIcon,
    BaseSvg,
    BaseIconButton,
    BaseTooltip,
    RoleTag,
    TableCard,
    tableClasses as c,
} from '@app/ui';

import { statusLabel, statusVariant } from '../../../../auth/ui/status';
import ConfirmAction from '../../../../core/ui/components/ConfirmAction.vue';
import type { ConfirmRequest } from '../../../../core/ui/components/confirm';
import { useLocale, useTranslate } from '../../../../core/ui/composables/useLocale';
import ShellLayout from '../../../../core/ui/layouts/ShellLayout.vue';
import AddMembersDialog from '../../components/AddMembersDialog.vue';
import TeamFormDialog from '../../components/TeamFormDialog.vue';

const props = defineProps<PropsOf<'teams/teams/show'>>();

const { t, tr } = useTranslate();
const { locale } = useLocale();
const editing = ref(false);
const adding = ref(false);
const confirm = ref<ConfirmRequest | null>(null);
const page = usePage();
// Un refus renvoyé par une action sans formulaire (M33 : le responsable, RG-24).
const refusal = computed(() => (page.props.errors as Record<string, string | undefined> | undefined)?.user);

const crumbs = computed(() => [{ label: props.team.name }]);
const count = computed(() => props.team.members.length);
const subtitle = computed(() =>
    [
        // La description finit souvent par un point, en trop devant « · ».
        props.team.description?.replace(/[.\s]+$/, ''),
        t(count.value === 1 ? 'teams.list.members_one' : 'teams.list.members_many', { count: count.value }),
        props.team.lead && t('teams.show.lead', { name: props.team.lead }),
        t('teams.show.created', {
            date: new Intl.DateTimeFormat(locale.value, { dateStyle: 'long' }).format(new Date(props.team.created_at)),
        }),
    ]
        .filter(Boolean)
        .join(' · '),
);
const inheritance = computed(() =>
    props.team.default_role
        ? t('teams.show.inheritance', { role: props.team.default_role.label })
        : t('teams.show.no_inheritance'),
);

/** « Hier », « 12 déc. » */
function when(item: TeamActivity): string {
    const date = new Date(item.at);
    const days = Math.round((startOfDay(new Date()) - startOfDay(date)) / 86_400_000);
    if (days === 0) return t('teams.activity.today');
    if (days === 1) return t('teams.activity.yesterday');
    return new Intl.DateTimeFormat(locale.value, { day: 'numeric', month: 'short' }).format(date);
}
function startOfDay(date: Date): number {
    return new Date(date.getFullYear(), date.getMonth(), date.getDate()).getTime();
}
const phrase = (item: TeamActivity) =>
    t(item.phrase, {
        actor: item.actor ?? t('audit.actor.system'),
        target: item.target ?? '',
        role: item.role ?? '',
    });

function remove(member: TeamMemberRow) {
    const role = props.team.default_role;
    confirm.value = {
        title: t('teams.remove.title', { name: member.name, team: props.team.name }),
        description: role
            ? t(role.permissions === 1 ? 'teams.remove.description_one' : 'teams.remove.description_many', {
                  name: member.name,
                  role: role.label,
                  count: role.permissions,
              })
            : t('teams.remove.description_none', { name: member.name }),
        confirmLabel: t('teams.remove.confirm'),
        icon: 'user-minus',
        badgeIcon: 'user-minus',
        href: `/admin/teams/${props.team.id}/members/${member.id}`,
    };
}

function destroy() {
    const role = props.team.default_role;
    const values = { count: count.value, role: role?.label ?? '' };
    confirm.value = {
        title: t('teams.delete.title', { name: props.team.name }),
        description: role
            ? t(count.value === 1 ? 'teams.delete.description_one' : 'teams.delete.description_many', values)
            : t('teams.delete.description_none'),
        confirmLabel: t('teams.delete.confirm'),
        href: `/admin/teams/${props.team.id}`,
        expected: props.team.confirmation,
        expectedLabel: t('teams.delete.expected', { name: props.team.confirmation }),
        data: { confirmation: props.team.confirmation },
    };
}
</script>

<template>
    <ShellLayout :title="team.name" :crumbs="crumbs">
        <template #header>
            <div class="flex flex-wrap items-end justify-between gap-6">
                <div class="flex min-w-0 items-center gap-4">
                    <span class="flex size-14 shrink-0 items-center justify-center rounded-card bg-surface">
                        <BaseSvg :svg="team.icon.svg" :size="24" />
                    </span>
                    <div class="flex min-w-0 flex-col gap-1.5">
                        <h1 class="text-[32px] leading-tight font-semibold tracking-[-0.6px]">{{ team.name }}</h1>
                        <p class="text-sm text-text-muted">{{ subtitle }}</p>
                    </div>
                </div>
                <div class="flex items-center gap-2.5">
                    <BaseButton v-if="can.delete" variant="secondary" icon="trash-2" @click="destroy">{{
                        t('teams.delete.action')
                    }}</BaseButton>
                    <BaseButton v-if="can.update" variant="secondary" icon="pencil" @click="editing = true">{{
                        t('core.common.edit')
                    }}</BaseButton>
                </div>
            </div>
        </template>

        <p v-if="refusal" class="mb-4 rounded-control bg-danger-soft px-4 py-3 text-[13px]">{{ tr(refusal) }}</p>

        <div class="grid grid-cols-1 items-start gap-6 xl:grid-cols-[minmax(0,1fr)_320px]">
            <TableCard>
                <template #filters>
                    <div class="flex w-full flex-wrap items-start justify-between gap-4">
                        <div class="flex flex-col gap-1">
                            <h2 class="text-xl font-semibold">{{ t('teams.show.members', { count }) }}</h2>
                            <p class="text-[13px] text-text-muted">{{ inheritance }}</p>
                        </div>
                        <BaseButton
                            v-if="can.manage_members"
                            variant="secondary"
                            icon="user-plus"
                            @click="adding = true"
                            >{{ t('teams.add.action') }}</BaseButton
                        >
                    </div>
                </template>
                <table :class="c.table">
                    <thead>
                        <tr>
                            <th :class="c.head">{{ t('teams.show.member') }}</th>
                            <th :class="c.head">{{ t('teams.show.place') }}</th>
                            <th :class="c.head">{{ t('teams.show.personal_roles') }}</th>
                            <th :class="c.head">{{ t('teams.show.status') }}</th>
                            <th :class="c.head"><span class="sr-only">{{ t('core.common.actions') }}</span></th>
                        </tr>
                    </thead>
                    <tbody>
                        <tr v-for="member in team.members" :key="member.id" :class="c.row">
                            <td :class="c.cell">
                                <Link :href="member.url" class="flex min-w-0 items-center gap-3">
                                    <BaseAvatar :name="member.name" :src="member.avatar_url" />
                                    <span class="flex min-w-0 flex-col">
                                        <span class="truncate text-sm font-semibold">{{ member.name }}</span>
                                        <span class="truncate text-xs text-text-muted">{{ member.email }}</span>
                                    </span>
                                </Link>
                            </td>
                            <td :class="c.cell">
                                <span
                                    v-if="member.is_lead"
                                    class="inline-flex rounded-pill bg-surface-raised px-3 py-[5px] text-xs font-semibold"
                                    >{{ t('teams.show.lead_place') }}</span
                                >
                                <span v-else class="text-text-muted">{{ t('teams.show.member_place') }}</span>
                            </td>
                            <td :class="c.cell">
                                <span v-if="member.roles.length" class="flex flex-wrap gap-1.5">
                                    <RoleTag
                                        v-for="role in member.roles"
                                        :key="role.label"
                                        :locked="role.is_system"
                                        :locked-label="t('teams.list.system_role')"
                                        >{{ role.label }}</RoleTag
                                    >
                                </span>
                                <span v-else class="text-text-muted">{{ t('teams.show.no_roles') }}</span>
                            </td>
                            <td :class="c.cell">
                                <BaseBadge :variant="statusVariant[member.status]" dot>{{
                                    t(statusLabel[member.status])
                                }}</BaseBadge>
                            </td>
                            <td :class="c.actions">
                                <template v-if="can.manage_members">
                                    <BaseTooltip v-if="member.is_lead" :label="t('teams.show.lead_note')">
                                        <span
                                            tabindex="0"
                                            class="inline-flex size-8 items-center justify-center rounded-full text-text-muted opacity-50"
                                            :aria-label="t('teams.show.lead_note')"
                                        >
                                            <BaseIcon name="crown" :size="16" />
                                        </span>
                                    </BaseTooltip>
                                    <BaseIconButton
                                        v-else
                                        icon="user-minus"
                                        size="sm"
                                        variant="ghost"
                                        :label="t('teams.remove.action', { name: member.name })"
                                        @click="remove(member)"
                                    />
                                </template>
                            </td>
                        </tr>
                        <tr v-if="team.members.length === 0">
                            <td colspan="5" class="px-2 py-10 text-center text-sm text-text-muted">
                                {{ t('teams.show.empty') }}
                            </td>
                        </tr>
                    </tbody>
                </table>
                <template v-if="team.lead_id && can.manage_members" #footer>
                    <p class="text-xs text-text-muted">{{ t('teams.show.lead_note') }}</p>
                </template>
            </TableCard>

            <aside class="flex flex-col gap-4">
                <section class="flex flex-col gap-3 rounded-card bg-surface p-5">
                    <h2 class="text-[11px] font-semibold tracking-[0.4px] text-text-muted">
                        {{ t('teams.show.default_role') }}
                    </h2>
                    <span v-if="team.default_role" class="flex">
                        <RoleTag :locked="team.default_role.is_system" :locked-label="t('teams.list.system_role')">{{
                            team.default_role.label
                        }}</RoleTag>
                    </span>
                    <span v-else class="text-[13px] text-text-muted">{{ t('teams.list.no_role') }}</span>
                    <p class="text-[13px] text-text-muted">{{ t('teams.show.default_role_hint') }}</p>
                </section>
                <section class="flex flex-col gap-3 rounded-card bg-surface p-5">
                    <h2 class="text-[11px] font-semibold tracking-[0.4px] text-text-muted">
                        {{ t('teams.show.activity') }}
                    </h2>
                    <ul v-if="activity.length" class="flex flex-col gap-3">
                        <li v-for="item in activity" :key="item.id" class="flex items-start justify-between gap-3">
                            <span class="text-[13px]">{{ phrase(item) }}</span>
                            <span class="shrink-0 text-xs text-text-muted">{{ when(item) }}</span>
                        </li>
                    </ul>
                    <p v-else class="text-[13px] text-text-muted">{{ t('teams.show.no_activity') }}</p>
                    <BaseButton v-if="audit_url" variant="secondary" size="sm" icon="scroll-text" :href="audit_url">{{
                        t('teams.show.audit_link')
                    }}</BaseButton>
                </section>
            </aside>
        </div>

        <TeamFormDialog v-model:open="editing" :options="form" :team="team" />
        <AddMembersDialog v-model:open="adding" :team="team" />
        <ConfirmAction v-model="confirm" />
    </ShellLayout>
</template>
