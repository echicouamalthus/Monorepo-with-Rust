<script setup lang="ts">
/**
 * « Ajouter à une équipe » (S21 · Équipes) : équipe, rôle dans l'équipe, et le rôle par défaut
 * hérité avec les droits qu'il apporterait. Équipes de la maquette jusqu'à U4 (D-116) : l'envoi
 * annonce « Bientôt ».
 */
import { computed, ref, watch } from 'vue';

import type { CapabilityLabel, TeamChoice, UserFile } from '@contracts';
import { BaseButton, BaseIcon, BaseRadioGroup, BaseSelect, FormDialog } from '@app/ui';

import { useLocale, useTranslate } from '../../../core/ui/composables/useLocale';
import { useSoon } from '../../../core/ui/composables/useSoon';
import { rightsResources } from '../rights';

const props = defineProps<{ file: UserFile; options: TeamChoice[]; labels: CapabilityLabel[] }>();
const open = defineModel<boolean>('open', { default: false });

const { t } = useTranslate();
const { locale } = useLocale();
const soon = useSoon();
const team = ref('');
const role = ref('member');
watch(open, (value) => {
    if (!value) return;
    team.value = props.options[0]?.name ?? '';
    role.value = 'member';
});

const teams = computed(() => props.options.map((option) => ({ value: option.name, label: option.name })));
// statiques: autorisé — les deux rôles dans une équipe sont un choix fixe du formulaire, pas une liste métier.
const roles = computed(() => [
    { value: 'member', label: t('users.teams.member'), description: t('users.teams.member_hint') },
    { value: 'lead', label: t('users.teams.lead'), description: t('users.teams.lead_hint') },
]);
const chosen = computed(() => props.options.find((option) => option.name === team.value));
const inherited = computed(() => {
    const option = chosen.value;
    if (!option?.default_role) return t('users.teams.no_default_role');
    if (option.gained.length === 0) return t('users.teams.default_role_nothing', { role: option.default_role });
    const resources = new Intl.ListFormat(locale.value, { type: 'conjunction' }).format(
        rightsResources(option.gained, props.labels, t),
    );
    const values = { role: option.default_role, count: option.gained.length, resources };
    return option.gained.length === 1
        ? t('users.teams.default_role_one', values)
        : t('users.teams.default_role', values);
});

function submit() {
    soon();
    open.value = false;
}
</script>

<template>
    <FormDialog
        v-model:open="open"
        :title="t('users.teams.add_title', { name: file.first_name })"
        :description="t('users.teams.add_description')"
        :close-label="t('core.common.close')"
        @submit="submit"
    >
        <BaseSelect id="add-team" v-model="team" :options="teams" :label="t('users.teams.team')" />
        <BaseRadioGroup id="add-team-role" v-model="role" :label="t('users.teams.role_in_team')" :options="roles" />
        <p class="flex gap-2.5 rounded-xl bg-surface-raised px-3.5 py-3 text-[13px] leading-normal text-text-muted">
            <BaseIcon name="info" :size="16" class="mt-0.5 shrink-0" />{{ inherited }}
        </p>
        <template #footer>
            <BaseButton variant="ghost" @click="open = false">{{ t('core.common.cancel') }}</BaseButton>
            <BaseButton type="submit" icon="plus" :disabled="!team">{{ t('users.teams.add_submit') }}</BaseButton>
        </template>
    </FormDialog>
</template>
