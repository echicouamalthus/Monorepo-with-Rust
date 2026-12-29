<script setup lang="ts">
/**
 * M29 « Changer d'équipe » : nouvelle équipe, puis ajouter ou remplacer les équipes actuelles.
 * Remplacer retire les comptes de leurs autres équipes, sauf de celles qu'ils dirigent (RG-24).
 */
import { useForm } from '@inertiajs/vue3';
import { computed, ref, watch } from 'vue';

import type { CountedOption, UserRow } from '@contracts';
import { BaseButton, BaseRadioGroup, BaseSelect, FormDialog } from '@app/ui';

import { useLocale, useTranslate } from '../../../core/ui/composables/useLocale';
import { selectionNames } from '../bulk';

const props = defineProps<{ users: UserRow[]; teams: CountedOption[] }>();
const open = defineModel<boolean>('open', { default: false });

const { t, tr } = useTranslate();
const { locale } = useLocale();
const team = ref('');
const mode = ref('add');
const form = useForm<{ user_ids: number[]; team_id: number | null; mode: string }>({
    user_ids: [],
    team_id: null,
    mode: 'add',
});
watch(open, (value) => {
    if (!value) return;
    team.value = '';
    mode.value = 'add';
    form.clearErrors();
});

const plural = (count: number, one: string, many: string) => t(count === 1 ? one : many, { count });
const teamOptions = computed(() => props.teams.map((option) => ({ value: option.value, label: option.label })));
const teamName = computed(() => props.teams.find((option) => option.value === team.value)?.label ?? '');
const current = computed(() => [
    ...new Set(props.users.map((user) => user.team).filter((name): name is string => Boolean(name))),
]);
// statiques: autorisé — ajouter ou remplacer est le choix fixe de la fenêtre, pas une liste métier.
const modes = computed(() => [
    { value: 'add', label: t('users.bulk.team_add'), description: t('users.bulk.team_add_hint') },
    {
        value: 'replace',
        label: t('users.bulk.team_replace'),
        description: current.value.length
            ? t('users.bulk.team_replace_hint', {
                  teams: new Intl.ListFormat(locale.value, { type: 'conjunction' }).format(current.value),
              })
            : t('users.bulk.team_replace_hint_none'),
    },
]);

const submitLabel = computed(() => {
    if (!team.value) return t('users.bulk.team_submit');
    return mode.value === 'add'
        ? t('users.bulk.team_submit_add', { team: teamName.value })
        : t('users.bulk.team_submit_replace', { team: teamName.value });
});

function submit() {
    if (!team.value || form.processing) return;
    form.user_ids = props.users.map((user) => user.id);
    form.team_id = Number(team.value);
    form.mode = mode.value;
    form.post('/admin/users/bulk/teams', { preserveScroll: true, onSuccess: () => (open.value = false) });
}
</script>

<template>
    <FormDialog
        v-model:open="open"
        :title="plural(users.length, 'users.bulk.team_title_one', 'users.bulk.team_title_many')"
        :description="`${selectionNames(
            users.map((user) => user.name),
            t,
        )}.`"
        :close-label="t('core.common.close')"
        :width="560"
        @submit="submit"
    >
        <BaseSelect
            id="bulk-team"
            v-model="team"
            :options="teamOptions"
            :label="t('users.bulk.team_label')"
            :placeholder="t('users.bulk.team_placeholder')"
        />
        <BaseRadioGroup
            id="bulk-team-mode"
            v-model="mode"
            :label="t('users.bulk.team_mode')"
            :options="modes"
            hide-label
        />
        <p v-if="form.errors.team_id || form.errors.user_ids" class="text-xs text-danger">
            {{ tr(form.errors.team_id ?? form.errors.user_ids) }}
        </p>
        <template #footer>
            <BaseButton variant="ghost" @click="open = false">{{ t('core.common.cancel') }}</BaseButton>
            <BaseButton type="submit" icon="users" :disabled="!team || form.processing">{{ submitLabel }}</BaseButton>
        </template>
    </FormDialog>
</template>
