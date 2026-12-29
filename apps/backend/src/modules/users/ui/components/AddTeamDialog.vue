<script setup lang="ts">
/**
 * « Ajouter à une équipe » (S21 · Équipes) : équipe, rôle dans l'équipe, et le rôle par défaut
 * hérité avec les droits qu'il apporterait. « Responsable » (qui remplace l'ancien) demande le
 * droit de modifier l'équipe : sans lui, le compte entre comme membre.
 */
import { useForm } from '@inertiajs/vue3';
import { computed, ref, watch } from 'vue';

import type { CapabilityLabel, TeamChoice, UserFile } from '@contracts';
import { BaseButton, BaseIcon, BaseRadioGroup, BaseSelect, FormDialog } from '@app/ui';

import { useLocale, useTranslate } from '../../../core/ui/composables/useLocale';
import { rightsResources } from '../rights';

const props = defineProps<{ file: UserFile; options: TeamChoice[]; labels: CapabilityLabel[]; canLead: boolean }>();
const open = defineModel<boolean>('open', { default: false });

const { t, tr } = useTranslate();
const { locale } = useLocale();
const team = ref('');
const role = ref('member');
const form = useForm<{ team_id: number | null; lead: boolean }>({ team_id: null, lead: false });
watch(open, (value) => {
    if (!value) return;
    team.value = props.options[0] ? String(props.options[0].id) : '';
    role.value = 'member';
    form.clearErrors();
});

const teams = computed(() => props.options.map((option) => ({ value: String(option.id), label: option.name })));
// statiques: autorisé — les deux rôles dans une équipe sont un choix fixe du formulaire, pas une liste métier.
const roles = computed(() => [
    { value: 'member', label: t('users.teams.member'), description: t('users.teams.member_hint') },
    { value: 'lead', label: t('users.teams.lead'), description: t('users.teams.lead_hint') },
]);
const chosen = computed(() => props.options.find((option) => String(option.id) === team.value));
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

// D-123 refuse sur `user_ids`, le compte qui entre dans l'équipe.
const refusal = computed(() => {
    const errors = form.errors as Record<string, string | undefined>;
    return errors.team_id ?? errors.user_ids;
});

function submit() {
    if (!chosen.value || form.processing) return;
    form.team_id = chosen.value.id;
    form.lead = props.canLead && role.value === 'lead';
    form.post(`${props.file.base_url}/teams`, { preserveScroll: true, onSuccess: () => (open.value = false) });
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
        <BaseRadioGroup
            v-if="canLead"
            id="add-team-role"
            v-model="role"
            :label="t('users.teams.role_in_team')"
            :options="roles"
        />
        <p class="flex gap-2.5 rounded-xl bg-surface-raised px-3.5 py-3 text-[13px] leading-normal text-text-muted">
            <BaseIcon name="info" :size="16" class="mt-0.5 shrink-0" />{{ inherited }}
        </p>
        <p v-if="refusal" class="text-xs text-danger">{{ tr(refusal) }}</p>
        <template #footer>
            <BaseButton variant="ghost" @click="open = false">{{ t('core.common.cancel') }}</BaseButton>
            <BaseButton type="submit" icon="plus" :disabled="!team || form.processing">{{
                t('users.teams.add_submit')
            }}</BaseButton>
        </template>
    </FormDialog>
</template>
