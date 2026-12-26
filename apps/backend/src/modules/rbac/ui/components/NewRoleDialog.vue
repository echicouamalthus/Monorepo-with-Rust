<script setup lang="ts">
/**
 * « Nouveau rôle » (M40) : nom, description, et point de départ (rôle vide ou copie des droits
 * d'un rôle existant). On arrive ensuite dans l'éditeur (S41) pour régler les permissions.
 */
import { useForm } from '@inertiajs/vue3';
import { computed, ref, watch } from 'vue';

import type { RoleSummary } from '@contracts';
import { BaseButton, BaseInput, BaseRadioGroup, BaseSelect, BaseTextarea, FormDialog } from '@app/ui';

import { useTranslate } from '../../../core/ui/composables/useLocale';

const props = defineProps<{ roles: RoleSummary[] }>();
const open = defineModel<boolean>('open', { default: false });

const { t, tr } = useTranslate();
const start = ref('empty');
const source = ref('');
const form = useForm<{ label: string; description: string; source_role_id: number | null }>({
    label: '',
    description: '',
    source_role_id: null,
});
const copyable = computed(() => props.roles.filter((role) => !role.is_super));
watch(open, (value) => {
    if (!value) return;
    form.reset();
    form.clearErrors();
    start.value = 'empty';
    source.value = String(copyable.value.at(-1)?.id ?? '');
});

// statiques: autorisé — les deux points de départ de M40 sont un choix fixe du formulaire.
const starts = computed(() => [
    { value: 'empty', label: t('rbac.new.start_empty'), description: t('rbac.new.start_empty_hint') },
    { value: 'copy', label: t('rbac.new.start_copy'), description: t('rbac.new.start_copy_hint') },
]);
const sources = computed(() =>
    copyable.value.map((role) => ({
        value: String(role.id),
        label:
            role.permissions.length === 1
                ? t('rbac.new.source_option_one', { label: role.label })
                : t('rbac.new.source_option', { label: role.label, count: role.permissions.length }),
    })),
);
const errors = computed(() => form.errors as Record<string, string | undefined>);

function submit() {
    form.transform((data) => ({
        ...data,
        source_role_id: start.value === 'copy' && source.value ? Number(source.value) : null,
    })).post('/admin/roles');
}
</script>

<template>
    <FormDialog
        v-model:open="open"
        :title="t('rbac.new.title')"
        :description="t('rbac.new.description')"
        :close-label="t('core.common.close')"
        @submit="submit"
    >
        <BaseInput
            id="new-role-label"
            v-model="form.label"
            :label="t('rbac.editor.name')"
            :placeholder="t('rbac.new.name_placeholder')"
            :error="tr(errors.label)"
            required
        />
        <BaseTextarea
            id="new-role-description"
            v-model="form.description"
            :label="t('rbac.editor.description')"
            :placeholder="t('rbac.new.description_placeholder')"
            :error="tr(errors.description)"
            :rows="3"
        />
        <BaseRadioGroup id="new-role-start" v-model="start" :label="t('rbac.new.start')" :options="starts" />
        <BaseSelect
            v-if="start === 'copy'"
            id="new-role-source"
            v-model="source"
            :options="sources"
            :label="t('rbac.new.source')"
            :error="tr(errors.source_role_id)"
        />
        <template #footer>
            <BaseButton variant="ghost" @click="open = false">{{ t('core.common.cancel') }}</BaseButton>
            <BaseButton type="submit" icon="arrow-right" :loading="form.processing" :disabled="!form.label.trim()">
                {{ t('rbac.new.submit') }}
            </BaseButton>
        </template>
    </FormDialog>
</template>
