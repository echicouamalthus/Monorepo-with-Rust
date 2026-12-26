<script setup lang="ts">
/**
 * `GET /admin/users/{id}/teams` (S21 · Équipes) : les équipes du compte, son rôle dans chacune et
 * le rôle hérité. Données de la maquette jusqu'au module Équipes (U4, D-116) : « Ajouter à une
 * équipe » ouvre sa fenêtre, dont l'envoi annonce « Bientôt », comme « Voir l'équipe ».
 */
import { ref } from 'vue';

import type { PropsOf } from '@contracts';
import { BaseButton, RoleTag } from '@app/ui';

import { useSoon } from '../../../../core/ui/composables/useSoon';
import { useLocale, useTranslate } from '../../../../core/ui/composables/useLocale';
import AddTeamDialog from '../../components/AddTeamDialog.vue';
import UserFileLayout from '../../components/UserFileLayout.vue';
import { monthYear } from '../../file';

defineProps<PropsOf<'users/users/teams'>>();

const { t } = useTranslate();
const { locale } = useLocale();
const soon = useSoon();
const adding = ref(false);
</script>

<template>
    <UserFileLayout :file="file">
        <section class="flex flex-col gap-4 rounded-card bg-surface p-6">
            <div class="flex flex-wrap items-start justify-between gap-4">
                <div class="flex flex-col gap-1">
                    <h2 class="text-xl font-semibold">{{ t('users.teams.title', { count: teams.length }) }}</h2>
                    <p class="text-[13px] text-text-muted">{{ t('users.teams.subtitle') }}</p>
                </div>
                <BaseButton
                    v-if="file.can.update && !file.account && team_options.length"
                    variant="secondary"
                    icon="plus"
                    @click="adding = true"
                >
                    {{ t('users.teams.add') }}
                </BaseButton>
            </div>
            <p v-if="teams.length === 0" class="text-[13px] text-text-muted">{{ t('users.teams.none') }}</p>
            <ul v-else class="flex flex-col">
                <li
                    v-for="team in teams"
                    :key="team.name"
                    class="grid grid-cols-[minmax(0,1fr)_auto_auto_auto] items-center gap-8 rounded-xl bg-surface-raised px-4 py-3.5"
                >
                    <span class="flex min-w-0 items-center gap-3">
                        <span
                            class="flex size-9 shrink-0 items-center justify-center rounded-control bg-accent-soft text-sm font-semibold text-accent"
                            aria-hidden="true"
                            >{{ team.name.charAt(0) }}</span
                        >
                        <span class="flex min-w-0 flex-col gap-0.5">
                            <span class="truncate text-sm font-semibold">{{ team.name }}</span>
                            <span class="text-xs text-text-muted">
                                {{
                                    team.lead && team.since
                                        ? t('users.teams.members_lead_since', {
                                              count: team.members,
                                              date: monthYear(team.since, locale),
                                          })
                                        : t('users.teams.members', { count: team.members })
                                }}
                            </span>
                        </span>
                    </span>
                    <span class="flex flex-col gap-0.5 text-[13px]">
                        <span class="text-xs text-text-muted">{{ t('users.teams.role_in_team') }}</span>
                        <span class="font-medium">{{
                            team.lead ? t('users.teams.lead') : t('users.teams.member')
                        }}</span>
                    </span>
                    <span class="flex flex-col items-start gap-1 text-[13px]">
                        <span class="text-xs text-text-muted">{{ t('users.teams.inherited_role') }}</span>
                        <RoleTag v-if="team.inherited_role">{{ team.inherited_role }}</RoleTag>
                        <span v-else class="text-text-muted">—</span>
                    </span>
                    <BaseButton variant="ghost" size="sm" icon="arrow-right" @click="soon">
                        {{ t('users.teams.view') }}
                    </BaseButton>
                </li>
            </ul>
            <p
                v-for="team in teams.filter((item) => item.inherited_role)"
                :key="`hint-${team.name}`"
                class="border-t border-border pt-4 text-xs text-text-muted"
            >
                {{
                    t('users.teams.remove_hint', {
                        name: file.first_name,
                        team: team.name,
                        role: team.inherited_role ?? '',
                    })
                }}
            </p>
        </section>

        <template #dialogs>
            <AddTeamDialog v-model:open="adding" :file="file" :options="team_options" :labels="capability_labels" />
        </template>
    </UserFileLayout>
</template>
