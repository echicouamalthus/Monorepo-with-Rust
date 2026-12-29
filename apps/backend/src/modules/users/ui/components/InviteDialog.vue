<script setup lang="ts">
/**
 * S25 : inviter des utilisateurs. Adresses en étiquettes, téléphone mobile facultatif pour
 * chacune (D-106), rôles, puis « Envoyer une invitation par email » (lien valable 7 jours) ou
 * « Créer les comptes maintenant » (mots de passe temporaires montrés ensuite par E24, D-113).
 * Au-delà de deux adresses, les suivantes se replient en « +N autre » (maquette) ; leurs
 * téléphones restent vides tant qu'elles ne sont pas dépliées. Les comptes rejoignent l'équipe
 * choisie (facultative ; « Aucune équipe » vaut `none`, Reka refusant une valeur vide).
 */
import { useForm } from '@inertiajs/vue3';
import { computed, reactive, ref, watch } from 'vue';

import type { CountedOption, RoleOption } from '@contracts';
import { BaseButton, BaseInput, BaseRadioGroup, BaseSelect, ChipInput, FormDialog } from '@app/ui';

import { useTranslate } from '../../../core/ui/composables/useLocale';

const props = defineProps<{ roles: RoleOption[]; ttlDays: number; phonePrefix: string; teams: CountedOption[] }>();
const open = defineModel<boolean>('open', { default: false });

const { t, tr } = useTranslate();
const emails = ref<string[]>([]);
const expanded = ref(false);
const phones = reactive<Record<string, string>>({});
const roleIds = ref<string[]>([]);
const team = ref('');
const form = useForm<{
    mode: string;
    entries: { email: string; phone: string | null }[];
    role_ids: number[];
    team_id: number | null;
}>({ mode: 'invite', entries: [], role_ids: [], team_id: null });

watch(open, (value) => {
    if (!value) return;
    emails.value = [];
    expanded.value = false;
    roleIds.value = [];
    team.value = '';
    Object.keys(phones).forEach((email) => delete phones[email]);
    form.reset();
    form.clearErrors();
});

// statiques: autorisé — les deux façons de créer les comptes sont un choix fixe du formulaire (D-113), pas une liste métier.
const modes = computed(() => [
    {
        value: 'invite',
        label: t('users.invite.mode_invite'),
        description: t('users.invite.mode_invite_hint', { days: props.ttlDays }),
    },
    { value: 'create', label: t('users.invite.mode_create'), description: t('users.invite.mode_create_hint') },
]);
const creating = computed(() => form.mode === 'create');

const roleLabel = (id: string) => props.roles.find((role) => String(role.id) === id)?.label ?? id;
const roleChoices = computed(() =>
    props.roles
        .filter((role) => !roleIds.value.includes(String(role.id)))
        .map((role) => ({ value: String(role.id), label: role.label })),
);

const COLLAPSE_AFTER = 2;
const phoneRows = computed(() => (expanded.value ? emails.value : emails.value.slice(0, COLLAPSE_AFTER)));
const hiddenCount = computed(() => emails.value.length - phoneRows.value.length);
const moreLabel = (count: number) => t(count === 1 ? 'users.invite.more_one' : 'users.invite.more_many', { count });
const phonesHint = computed(() =>
    hiddenCount.value > 0
        ? t(hiddenCount.value === 1 ? 'users.invite.phones_hint_hidden_one' : 'users.invite.phones_hint_hidden_many', {
              count: hiddenCount.value,
          })
        : t('users.invite.phones_hint'),
);
// Un numéro saisi sans indicatif reçoit celui affiché devant le champ.
const fullPhone = (value: string | undefined) => {
    const number = value?.trim();
    if (!number) return null;
    return number.startsWith('+') ? number : `${props.phonePrefix} ${number}`;
};

const NO_TEAM = 'none';
const teamChoices = computed(() => [
    { value: NO_TEAM, label: t('users.invite.no_team') },
    ...props.teams.map((option) => ({ value: option.value, label: option.label })),
]);

const EMAIL = /^[^\s@]+@[^\s@]+\.[^\s@]+$/;
const errors = computed(() => form.errors as Record<string, string | undefined>);
// Les erreurs du serveur portent sur `entries.<rang>.email` : l'étiquette concernée passe en rouge.
const refused = computed(() => emails.value.filter((_, index) => errors.value[`entries.${index}.email`] !== undefined));
const flagged = (email: string) => !EMAIL.test(email) || refused.value.includes(email);
const emailError = computed(() => {
    const first = emails.value.findIndex((_, index) => errors.value[`entries.${index}.email`]);
    if (first >= 0) return tr(errors.value[`entries.${first}.email`]);
    if (emails.value.some((email) => !EMAIL.test(email))) return t('core.validation.email');
    return tr(errors.value.entries);
});
const phoneError = (index: number) => tr(errors.value[`entries.${index}.phone`]);

const count = computed(() => emails.value.length);
const ready = computed(() => count.value > 0 && emails.value.every((email) => EMAIL.test(email)) && !form.processing);
const submitLabel = computed(() =>
    creating.value
        ? count.value > 1
            ? t('users.invite.submit_create_many', { count: count.value })
            : t('users.invite.submit_create_one')
        : count.value > 1
          ? t('users.invite.submit_invite_many', { count: count.value })
          : t('users.invite.submit_invite_one'),
);

function submit() {
    if (!ready.value) return;
    form.transform((data) => ({
        ...data,
        entries: emails.value.map((email) => ({ email, phone: fullPhone(phones[email]) })),
        role_ids: roleIds.value.map(Number),
        team_id: team.value && team.value !== NO_TEAM ? Number(team.value) : null,
    })).post('/admin/users', { preserveScroll: true, onSuccess: () => (open.value = false) });
}
</script>

<template>
    <FormDialog
        v-model:open="open"
        :title="t('users.invite.title')"
        :description="creating ? t('users.invite.description_create') : t('users.invite.description_invite')"
        :close-label="t('core.common.close')"
        :width="540"
        plain
        @submit="submit"
    >
        <ChipInput
            id="invite-emails"
            v-model="emails"
            v-model:expanded="expanded"
            type="email"
            :label="t('users.invite.emails')"
            :placeholder="t('users.invite.emails_placeholder')"
            :remove-label="t('users.invite.remove')"
            :flagged="flagged"
            :error="emailError"
            :collapse-after="COLLAPSE_AFTER"
            :more-label="moreLabel"
        />

        <fieldset v-if="emails.length" class="flex flex-col gap-2">
            <legend class="mb-2 text-[13px] font-medium">{{ t('users.invite.phones') }}</legend>
            <div
                v-for="(email, index) in phoneRows"
                :key="email"
                class="grid grid-cols-[180px_minmax(0,1fr)] items-start gap-3"
            >
                <span class="truncate pt-3.5 text-[13px] font-medium">{{ email }}</span>
                <BaseInput
                    :id="`invite-phone-${index}`"
                    v-model="phones[email]"
                    type="tel"
                    autocomplete="off"
                    :prefix="phonePrefix"
                    :aria-label="t('users.invite.phone_of', { email })"
                    :placeholder="t('users.invite.phone_placeholder')"
                    :error="phoneError(index)"
                />
            </div>
            <p class="text-xs leading-normal text-text-muted">{{ phonesHint }}</p>
        </fieldset>

        <ChipInput
            id="invite-roles"
            v-model="roleIds"
            :label="t('users.invite.roles')"
            :remove-label="t('users.invite.remove')"
            :display="roleLabel"
            :editable="false"
            :choices="roleChoices"
            :add-label="t('users.invite.add_role')"
            :error="tr(errors.role_ids)"
        />

        <BaseSelect
            id="invite-team"
            v-model="team"
            :label="t('users.invite.team')"
            :options="teamChoices"
            :placeholder="t('users.invite.no_team')"
            :error="tr(errors.team_id)"
        />

        <BaseRadioGroup id="invite-mode" v-model="form.mode" :label="t('users.invite.mode')" :options="modes" />

        <template #footer>
            <p class="mr-auto text-xs text-text-muted">
                {{ creating ? t('users.invite.note_create') : t('users.invite.note_invite', { days: ttlDays }) }}
            </p>
            <BaseButton variant="ghost" @click="open = false">{{ t('core.common.cancel') }}</BaseButton>
            <BaseButton
                type="submit"
                :icon="creating ? 'user-plus' : 'send'"
                :disabled="!ready"
                :loading="form.processing"
            >
                {{ submitLabel }}
            </BaseButton>
        </template>
    </FormDialog>
</template>
