<script setup lang="ts">
/**
 * « Ajouter des membres » (M32) : recherche par nom ou adresse, membres actuels masqués,
 * sélection multiple gardée d'une recherche à l'autre. Le bandeau dit qui héritera du rôle par
 * défaut, et qu'un compte suspendu l'aura à sa réactivation.
 */
import { useForm } from '@inertiajs/vue3';
import { computed, ref, watch } from 'vue';

import type { TeamCandidate, TeamDetail } from '@contracts';
import { BaseAvatar, BaseButton, BaseCheckbox, BaseIcon, FormDialog, SearchField } from '@app/ui';

import { useLocale, useTranslate } from '../../../core/ui/composables/useLocale';
import { useCandidates } from '../candidates';

const props = defineProps<{ team: TeamDetail }>();
const open = defineModel<boolean>('open', { default: false });

const { t, tr } = useTranslate();
const { locale } = useLocale();
const candidates = useCandidates(() => props.team.id);
const chosen = ref<TeamCandidate[]>([]);
const form = useForm<{ user_ids: number[] }>({ user_ids: [] });

watch(open, (value) => {
    if (!value) return;
    chosen.value = [];
    form.clearErrors();
    candidates.reset();
});

/** Les comptes choisis restent en tête, même quand la recherche ne les trouve plus. */
const rows = computed(() => [
    ...chosen.value,
    ...candidates.results.value.filter((candidate) => !chosen.value.some((member) => member.id === candidate.id)),
]);
const isChosen = (candidate: TeamCandidate) => chosen.value.some((member) => member.id === candidate.id);
function toggle(candidate: TeamCandidate, value: boolean | 'indeterminate') {
    chosen.value =
        value === true ? [...chosen.value, candidate] : chosen.value.filter((member) => member.id !== candidate.id);
}

const currentTeams = (candidate: TeamCandidate) =>
    candidate.teams.length
        ? t('teams.add.current', {
              teams: new Intl.ListFormat(locale.value, { type: 'conjunction' }).format(candidate.teams),
          })
        : t('teams.add.no_team');

const summary = computed(() => {
    const count = chosen.value.length;
    const role = props.team.default_role?.label;
    if (count === 0 || !role) return '';
    const inherit = count === 1 ? t('teams.add.inherit_one', { role }) : t('teams.add.inherit_many', { count, role });
    const suspended = chosen.value
        .filter((member) => member.status === 'suspended')
        .map((member) => t('teams.add.suspended', { name: member.name }));
    return [inherit, ...suspended].join(' ');
});

function submit() {
    form.transform(() => ({ user_ids: chosen.value.map((member) => member.id) })).post(
        `/admin/teams/${props.team.id}/members`,
        { preserveScroll: true, onSuccess: () => (open.value = false) },
    );
}
</script>

<template>
    <FormDialog
        v-model:open="open"
        :title="t('teams.add.title', { name: team.name })"
        :description="t('teams.add.description')"
        :close-label="t('core.common.close')"
        :width="560"
        @submit="submit"
    >
        <SearchField
            id="team-add-search"
            v-model="candidates.term.value"
            :label="t('teams.add.search')"
            :placeholder="t('teams.add.search')"
            shortcut="Ctrl K"
        />
        <ul class="flex max-h-80 flex-col gap-1 overflow-y-auto">
            <li v-for="candidate in rows" :key="candidate.id">
                <div
                    class="flex items-center gap-3 rounded-control px-3 py-2.5 transition-colors duration-150"
                    :class="isChosen(candidate) ? 'bg-accent-soft' : 'hover:bg-surface-raised'"
                >
                    <BaseCheckbox
                        :id="`team-add-${candidate.id}`"
                        :model-value="isChosen(candidate)"
                        @update:model-value="(value) => toggle(candidate, value)"
                    />
                    <label
                        :for="`team-add-${candidate.id}`"
                        class="flex min-w-0 flex-1 cursor-pointer items-center gap-3"
                    >
                        <BaseAvatar :name="candidate.name" :src="candidate.avatar_url" size="sm" />
                        <span class="flex min-w-0 flex-col">
                            <span class="truncate text-[13px] font-semibold">{{ candidate.name }}</span>
                            <span class="truncate text-xs text-text-muted">{{ currentTeams(candidate) }}</span>
                        </span>
                    </label>
                </div>
            </li>
            <li
                v-if="rows.length === 0 && !candidates.loading.value"
                class="px-3 py-6 text-center text-[13px] text-text-muted"
            >
                {{ t('teams.add.empty') }}
            </li>
        </ul>
        <p v-if="form.errors.user_ids" class="text-xs text-danger">{{ tr(form.errors.user_ids) }}</p>
        <p
            v-if="summary"
            class="flex items-start gap-2.5 rounded-control bg-warning-soft px-3.5 py-3 text-[13px] leading-normal"
        >
            <BaseIcon name="triangle-alert" :size="16" class="mt-0.5 shrink-0 text-warning" />
            {{ summary }}
        </p>
        <template #footer>
            <BaseButton variant="ghost" @click="open = false">{{ t('core.common.cancel') }}</BaseButton>
            <BaseButton type="submit" icon="user-plus" :loading="form.processing" :disabled="chosen.length === 0">
                {{
                    chosen.length === 1
                        ? t('teams.add.submit_one')
                        : t('teams.add.submit_many', { count: chosen.length })
                }}
            </BaseButton>
        </template>
    </FormDialog>
</template>
