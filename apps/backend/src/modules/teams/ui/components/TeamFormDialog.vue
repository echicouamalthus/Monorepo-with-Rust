<script setup lang="ts">
/**
 * « Créer une équipe » (M30) et « Modifier l'équipe » (M31) : nom, description, icône,
 * responsable, rôle par défaut. À la création, on choisit aussi les premiers membres (le
 * responsable en fait partie) ; à la modification, le responsable est choisi parmi les membres.
 */
import { useForm } from '@inertiajs/vue3';
import { computed, ref, watch } from 'vue';

import type { TeamCandidate, TeamDetail, TeamFormOptions } from '@contracts';
import { BaseAvatar, BaseButton, BaseIcon, BaseInput, BaseSelect, BaseTextarea, FormDialog } from '@app/ui';

import { useTranslate } from '../../../core/ui/composables/useLocale';
import { useCandidates } from '../candidates';
import IconPicker from './IconPicker.vue';

const props = defineProps<{ options: TeamFormOptions; team?: TeamDetail | null }>();
const open = defineModel<boolean>('open', { default: false });

const { t, tr } = useTranslate();
const NONE = 'none';
const editing = computed(() => !!props.team);

type Fields = {
    name: string;
    description: string;
    icon: string;
    lead_id: number | null;
    default_role_id: number | null;
    member_ids: number[];
};
const form = useForm<Fields>({
    name: '',
    description: '',
    icon: '',
    lead_id: null,
    default_role_id: null,
    member_ids: [],
});
const lead = ref(NONE);
const role = ref(NONE);
/** Les membres choisis à la création, gardés d'une recherche à l'autre. */
const chosen = ref<TeamCandidate[]>([]);
const candidates = useCandidates();
const picker = ref<InstanceType<typeof IconPicker> | null>(null);

watch(open, (value) => {
    if (!value) return;
    form.clearErrors();
    const team = props.team;
    form.defaults({
        name: team?.name ?? '',
        description: team?.description ?? '',
        icon: team?.icon.name ?? props.options.icons[0]?.name ?? '',
        lead_id: null,
        default_role_id: null,
        member_ids: [],
    });
    form.reset();
    lead.value = team?.lead_id ? String(team.lead_id) : NONE;
    role.value = team?.default_role ? String(team.default_role.id) : NONE;
    chosen.value = [];
    candidates.reset();
    picker.value?.reset();
});

// statiques: autorisé — « Aucun » complète les comptes et les rôles venus du serveur.
const leadOptions = computed(() => {
    const people = props.team
        ? props.team.members.map((member) => ({ value: String(member.id), label: member.name }))
        : props.options.people.map((person) => ({ value: String(person.id), label: person.name }));
    // RG-24 : une équipe qui a un responsable en garde un.
    const none = props.team?.lead_id ? [] : [{ value: NONE, label: t('teams.form.no_lead') }];
    return [...none, ...people];
});
// statiques: autorisé — « Aucun » complète les rôles venus du serveur.
const roleOptions = computed(() => [
    { value: NONE, label: t('teams.form.no_role') },
    ...props.options.roles.map((option) => ({ value: String(option.id), label: option.label })),
]);
const selectedRole = computed(() => props.options.roles.find((option) => String(option.id) === role.value));

/** Les membres de la nouvelle équipe : ceux choisis, plus le responsable. */
const memberCount = computed(() => {
    const ids = new Set(chosen.value.map((member) => member.id));
    if (lead.value !== NONE) ids.add(Number(lead.value));
    return ids.size;
});
const inheritance = computed(() => {
    const current = selectedRole.value;
    if (!current || memberCount.value === 0) return '';
    const permissions =
        current.permissions === 1
            ? t('teams.form.permissions_one')
            : t('teams.form.permissions_many', { count: current.permissions });
    const values = { count: memberCount.value, role: current.label, permissions };
    return memberCount.value === 1 ? t('teams.form.inherit_one', values) : t('teams.form.inherit_many', values);
});
const roleWarning = computed(() => {
    const count = props.team?.members.length ?? 0;
    return count === 1 ? t('teams.form.role_change_one') : t('teams.form.role_change_many', { count });
});

const shownCandidates = computed(() =>
    candidates.results.value.filter((candidate) => !chosen.value.some((member) => member.id === candidate.id)),
);
function choose(candidate: TeamCandidate) {
    chosen.value = [...chosen.value, candidate];
    candidates.term.value = '';
}
function drop(id: number) {
    chosen.value = chosen.value.filter((member) => member.id !== id);
}

const errors = computed(() => form.errors as Record<string, string | undefined>);

function submit() {
    form.transform((data) => ({
        ...data,
        lead_id: lead.value === NONE ? null : Number(lead.value),
        default_role_id: role.value === NONE ? null : Number(role.value),
        member_ids: editing.value ? [] : chosen.value.map((member) => member.id),
    }));
    const options = { preserveScroll: true, onSuccess: () => (open.value = false) };
    if (props.team) form.put(`/admin/teams/${props.team.id}`, options);
    else form.post('/admin/teams', options);
}
</script>

<template>
    <FormDialog
        v-model:open="open"
        :title="team ? t('teams.form.edit_title', { name: team.name }) : t('teams.form.create_title')"
        :description="team ? t('teams.form.edit_description') : t('teams.form.create_description')"
        :close-label="t('core.common.close')"
        :width="560"
        @submit="submit"
    >
        <BaseInput
            id="team-name"
            v-model="form.name"
            :label="t('teams.form.name')"
            :hint="t('teams.form.name_hint')"
            :error="tr(errors.name)"
            required
        />
        <BaseTextarea
            id="team-description"
            v-model="form.description"
            :label="t('teams.form.description')"
            :error="tr(errors.description)"
            :rows="3"
        />
        <IconPicker
            ref="picker"
            v-model="form.icon"
            :suggestions="options.icons"
            :current="team?.icon"
            :error="tr(errors.icon)"
        />
        <BaseSelect
            id="team-lead"
            v-model="lead"
            :options="leadOptions"
            :label="t('teams.form.lead')"
            :hint="team ? t('teams.form.lead_hint') : undefined"
            :error="tr(errors.lead_id)"
        />
        <BaseSelect
            id="team-role"
            v-model="role"
            :options="roleOptions"
            :label="t('teams.form.default_role')"
            :hint="team ? undefined : t('teams.form.default_role_hint')"
            :error="tr(errors.default_role_id)"
        />
        <p
            v-if="team && team.members.length > 0"
            class="flex items-start gap-2.5 rounded-control bg-warning-soft px-3.5 py-3 text-[13px] leading-normal"
        >
            <BaseIcon name="triangle-alert" :size="16" class="mt-0.5 shrink-0 text-warning" />
            {{ roleWarning }}
        </p>

        <div v-if="!team" class="flex flex-col">
            <div class="relative">
                <BaseInput
                    id="team-members"
                    v-model="candidates.term.value"
                    :label="t('teams.form.members')"
                    :placeholder="t('teams.form.members_placeholder')"
                    :error="tr(errors.member_ids)"
                    autocomplete="off"
                />
                <ul
                    v-if="candidates.term.value.trim() && shownCandidates.length"
                    class="absolute inset-x-0 top-full z-60 mt-1 flex max-h-56 flex-col overflow-y-auto rounded-control border border-border bg-surface p-1 shadow-lg"
                >
                    <li v-for="candidate in shownCandidates" :key="candidate.id">
                        <button
                            type="button"
                            class="flex w-full items-center gap-2.5 rounded-control px-2.5 py-2 text-left hover:bg-surface-raised"
                            @click="choose(candidate)"
                        >
                            <BaseAvatar :name="candidate.name" :src="candidate.avatar_url" size="sm" />
                            <span class="flex min-w-0 flex-col">
                                <span class="truncate text-[13px] font-semibold">{{ candidate.name }}</span>
                                <span class="truncate text-xs text-text-muted">{{ candidate.email }}</span>
                            </span>
                        </button>
                    </li>
                </ul>
            </div>
            <div v-if="chosen.length" class="mt-2 flex flex-wrap gap-2">
                <span
                    v-for="member in chosen"
                    :key="member.id"
                    class="inline-flex items-center gap-1.5 rounded-pill border border-border py-1 pr-1.5 pl-3 text-xs font-semibold"
                >
                    {{ member.name }}
                    <button
                        type="button"
                        class="flex size-5 items-center justify-center rounded-full text-text-muted hover:text-text-primary"
                        :aria-label="t('teams.form.remove_chosen', { name: member.name })"
                        @click="drop(member.id)"
                    >
                        <BaseIcon name="x" :size="12" />
                    </button>
                </span>
            </div>
        </div>
        <p
            v-if="!team && inheritance"
            class="flex items-start gap-2.5 rounded-control bg-surface-raised px-3.5 py-3 text-[13px] leading-normal"
        >
            <BaseIcon name="info" :size="16" class="mt-0.5 shrink-0 text-text-muted" />
            {{ inheritance }}
        </p>

        <template #footer>
            <BaseButton variant="ghost" @click="open = false">{{ t('core.common.cancel') }}</BaseButton>
            <BaseButton
                type="submit"
                :icon="team ? 'check' : 'plus'"
                :loading="form.processing"
                :disabled="!form.name.trim()"
            >
                {{ team ? t('teams.form.save') : t('teams.form.create') }}
            </BaseButton>
        </template>
    </FormDialog>
</template>
