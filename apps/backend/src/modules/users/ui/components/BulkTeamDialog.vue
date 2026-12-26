<script setup lang="ts">
/**
 * M29 « Changer d'équipe » : nouvelle équipe, puis ajouter ou remplacer les équipes actuelles.
 * Les équipes arrivent au lot U4 (D-042) : la fenêtre est celle de la maquette, avec ses équipes
 * (D-116), et son envoi annonce « Bientôt ».
 */
import { computed, ref, watch } from 'vue';

import type { UserRow } from '@contracts';
import { BaseButton, BaseRadioGroup, BaseSelect, FormDialog } from '@app/ui';

import { useLocale, useTranslate } from '../../../core/ui/composables/useLocale';
import { useSoon } from '../../../core/ui/composables/useSoon';
import { selectionNames } from '../bulk';

const props = defineProps<{ users: UserRow[]; teams: string[] }>();
const open = defineModel<boolean>('open', { default: false });

const { t } = useTranslate();
const { locale } = useLocale();
const soon = useSoon();
const team = ref('');
const mode = ref('add');
watch(open, (value) => {
    if (!value) return;
    team.value = '';
    mode.value = 'add';
});

const plural = (count: number, one: string, many: string) => t(count === 1 ? one : many, { count });
const teamOptions = computed(() => props.teams.map((name) => ({ value: name, label: name })));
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
        ? t('users.bulk.team_submit_add', { team: team.value })
        : t('users.bulk.team_submit_replace', { team: team.value });
});

function submit() {
    if (!team.value) return;
    soon();
    open.value = false;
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
        <template #footer>
            <BaseButton variant="ghost" @click="open = false">{{ t('core.common.cancel') }}</BaseButton>
            <BaseButton type="submit" icon="users" :disabled="!team">{{ submitLabel }}</BaseButton>
        </template>
    </FormDialog>
</template>
