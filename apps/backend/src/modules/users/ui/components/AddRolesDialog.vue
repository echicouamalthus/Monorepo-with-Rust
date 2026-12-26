<script setup lang="ts">
/**
 * M24 « Ajouter un rôle » : recherche, un ou plusieurs rôles cochés (ceux déjà attribués sont
 * masqués), et ce que l'ajout change pour la personne (droits qu'aucun de ses rôles n'accorde).
 */
import { useForm } from '@inertiajs/vue3';
import { computed, ref, watch } from 'vue';

import type { CapabilityLabel, RoleChoice, UserFile } from '@contracts';
import { BaseButton, BaseCheckbox, BaseIcon, FormDialog, SearchField } from '@app/ui';

import { useLocale, useTranslate } from '../../../core/ui/composables/useLocale';
import { rightsSummary } from '../rights';

const props = defineProps<{
    file: UserFile;
    options: RoleChoice[];
    held: string[];
    labels: CapabilityLabel[];
}>();
const open = defineModel<boolean>('open', { default: false });

const { t, tr } = useTranslate();
const { locale } = useLocale();
const form = useForm<{ role_ids: number[] }>({ role_ids: [] });
const search = ref('');
watch(open, (value) => {
    if (!value) return;
    form.reset();
    form.clearErrors();
    search.value = '';
});

const fold = (text: string) =>
    text
        .normalize('NFD')
        .replace(/\p{Diacritic}/gu, '')
        .toLocaleLowerCase();
const shown = computed(() => {
    const query = fold(search.value.trim());
    return props.options.filter((role) => !query || fold(`${role.label} ${role.description ?? ''}`).includes(query));
});
const current = computed(() =>
    new Intl.ListFormat(locale.value, { type: 'conjunction' }).format(props.file.roles.map((role) => role.label)),
);
const description = computed(() =>
    props.file.roles.length
        ? t('users.roles.add_description_held', { roles: current.value })
        : t('users.roles.add_description'),
);

function toggle(id: number, checked: boolean | 'indeterminate') {
    form.role_ids = checked === true ? [...form.role_ids, id] : form.role_ids.filter((value) => value !== id);
}

// Les droits que les rôles cochés ajoutent à ceux que la personne a déjà.
const gained = computed(() => {
    const held = new Set(props.held);
    const names = new Set<string>();
    for (const role of props.options) {
        if (!form.role_ids.includes(role.id)) continue;
        for (const name of role.capabilities) if (!held.has(name)) names.add(name);
    }
    return [...names];
});
const impact = computed(() => {
    if (gained.value.length === 0) return t('users.roles.impact_none', { name: props.file.first_name });
    const values = {
        name: props.file.first_name,
        count: gained.value.length,
        rights: rightsSummary(gained.value, props.labels, t),
    };
    return gained.value.length === 1 ? t('users.roles.impact_one', values) : t('users.roles.impact', values);
});
const roleError = computed(
    () => tr(form.errors.role_ids) ?? tr((form.errors as Record<string, string | undefined>).user),
);

function submit() {
    if (form.role_ids.length === 0) return;
    form.post(`/admin/users/${props.file.id}/roles`, {
        preserveScroll: true,
        onSuccess: () => (open.value = false),
    });
}
</script>

<template>
    <FormDialog
        v-model:open="open"
        :title="t('users.roles.add_title', { name: file.first_name })"
        :description="description"
        :close-label="t('core.common.close')"
        @submit="submit"
    >
        <SearchField
            id="add-role-search"
            v-model="search"
            :label="t('users.roles.search')"
            :placeholder="t('users.roles.search')"
        />
        <p v-if="options.length === 0" class="text-[13px] text-text-muted">{{ t('users.roles.all_assigned') }}</p>
        <p v-else-if="shown.length === 0" class="text-[13px] text-text-muted">{{ t('users.roles.no_match') }}</p>
        <ul v-else class="flex max-h-[280px] flex-col gap-0.5 overflow-y-auto">
            <li
                v-for="role in shown"
                :key="role.id"
                class="flex items-center gap-3 rounded-xl px-3 py-2.5 hover:bg-surface-raised"
                :class="form.role_ids.includes(role.id) && 'bg-accent-soft hover:bg-accent-soft'"
            >
                <BaseCheckbox
                    :id="`add-role-${role.id}`"
                    class="min-w-0 flex-1"
                    :model-value="form.role_ids.includes(role.id)"
                    :label="role.label"
                    :description="role.description ?? t('users.roles.no_description')"
                    @update:model-value="toggle(role.id, $event)"
                />
                <span class="text-xs whitespace-nowrap text-text-muted">{{
                    t('users.roles.rights_count', { count: role.capabilities.length })
                }}</span>
            </li>
        </ul>
        <p
            v-if="form.role_ids.length"
            class="flex gap-2.5 rounded-xl bg-surface-raised px-3.5 py-3 text-[13px] leading-normal text-text-muted"
        >
            <BaseIcon name="info" :size="16" class="mt-0.5 shrink-0" />{{ impact }}
        </p>
        <p v-if="roleError" class="text-xs text-danger">{{ roleError }}</p>
        <template #footer>
            <BaseButton variant="ghost" @click="open = false">{{ t('core.common.cancel') }}</BaseButton>
            <BaseButton type="submit" icon="plus" :disabled="form.role_ids.length === 0" :loading="form.processing">
                {{
                    form.role_ids.length > 1
                        ? t('users.roles.add_many', { count: form.role_ids.length })
                        : t('users.roles.add_one')
                }}
            </BaseButton>
        </template>
    </FormDialog>
</template>
