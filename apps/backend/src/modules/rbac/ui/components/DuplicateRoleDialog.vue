<script setup lang="ts">
/**
 * « Dupliquer le rôle » (M41) : les droits et leurs portées sont copiés, aucun titulaire.
 * On arrive ensuite dans l'éditeur de la copie.
 */
import { useForm } from '@inertiajs/vue3';
import { computed, watch } from 'vue';

import type { RoleSummary } from '@contracts';
import { BaseButton, BaseCheckbox, BaseInput, FormDialog } from '@app/ui';

import { useTranslate } from '../../../core/ui/composables/useLocale';

const props = defineProps<{ role: RoleSummary | null }>();
const open = defineModel<boolean>('open', { default: false });

const { t, tr } = useTranslate();
const form = useForm({ label: '', copy_description: true });
watch(open, (value) => {
    if (!value || !props.role) return;
    form.clearErrors();
    form.label = t('rbac.duplicate.default_label', { label: props.role.label });
    form.copy_description = true;
});
const description = computed(() => {
    const count = props.role?.permissions.length ?? 0;
    return count === 1 ? t('rbac.duplicate.description_one') : t('rbac.duplicate.description', { count });
});

function submit() {
    if (!props.role) return;
    // L'éditeur de la copie réutilise la page : sans cela, la fenêtre resterait ouverte.
    form.post(`/admin/roles/${props.role.id}/duplicates`, { onSuccess: () => (open.value = false) });
}
</script>

<template>
    <FormDialog
        v-model:open="open"
        :title="t('rbac.duplicate.title', { label: role?.label ?? '' })"
        :description="description"
        :close-label="t('core.common.close')"
        @submit="submit"
    >
        <BaseInput
            id="duplicate-label"
            v-model="form.label"
            :label="t('rbac.duplicate.name')"
            :error="tr(form.errors.label)"
            required
        />
        <BaseCheckbox v-model="form.copy_description" :label="t('rbac.duplicate.copy_description')" />
        <template #footer>
            <BaseButton variant="ghost" @click="open = false">{{ t('core.common.cancel') }}</BaseButton>
            <BaseButton type="submit" icon="copy" :loading="form.processing" :disabled="!form.label.trim()">
                {{ t('rbac.duplicate.submit') }}
            </BaseButton>
        </template>
    </FormDialog>
</template>
