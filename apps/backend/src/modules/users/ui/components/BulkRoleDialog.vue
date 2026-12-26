<script setup lang="ts">
/**
 * M29 « Attribuer un rôle » : un rôle s'ajoute aux rôles actuels des comptes sélectionnés. Les
 * rôles super ne s'attribuent pas en groupe (fiche, S28) ; ceux qui ont déjà le rôle sont laissés
 * tels quels, et l'encadré le dit avant l'envoi.
 */
import { useForm } from '@inertiajs/vue3';
import { computed, ref, watch } from 'vue';

import type { RoleOption, UserRow } from '@contracts';
import { BaseButton, BaseIcon, BaseRadioGroup, FormDialog, SearchField } from '@app/ui';

import { useTranslate } from '../../../core/ui/composables/useLocale';
import { selectionNames } from '../bulk';

const props = defineProps<{ users: UserRow[]; roles: RoleOption[] }>();
const open = defineModel<boolean>('open', { default: false });

const { t, tr } = useTranslate();
const search = ref('');
const roleId = ref('');
const form = useForm<{ user_ids: number[]; role_id: number | null }>({ user_ids: [], role_id: null });
watch(open, (value) => {
    if (!value) return;
    search.value = '';
    roleId.value = '';
    form.clearErrors();
});

const plural = (count: number, one: string, many: string, params: Record<string, unknown> = {}) =>
    t(count === 1 ? one : many, { count, ...params });

const options = computed(() => {
    const wanted = search.value.trim().toLocaleLowerCase();
    return props.roles
        .filter((role) => !role.is_super)
        .filter((role) => !wanted || role.label.toLocaleLowerCase().includes(wanted))
        .map((role) => ({ value: String(role.id), label: role.label, description: role.description ?? undefined }));
});
const role = computed(() => props.roles.find((candidate) => String(candidate.id) === roleId.value));
const holders = computed(() =>
    role.value ? props.users.filter((user) => user.roles.some((badge) => badge.id === role.value?.id)).length : 0,
);
const recipients = computed(() => props.users.length - holders.value);
const info = computed(() => {
    if (!role.value) return t('users.bulk.role_pick');
    if (recipients.value === 0) return t('users.bulk.role_info_nobody', { role: role.value.label });
    const receive = plural(recipients.value, 'users.bulk.role_info_one', 'users.bulk.role_info_many', {
        role: role.value.label,
    });
    const already =
        holders.value === 0
            ? t('users.bulk.role_none_has')
            : plural(holders.value, 'users.bulk.role_some_have_one', 'users.bulk.role_some_have_many');
    return `${receive} ${already}`;
});

function submit() {
    if (!role.value || recipients.value === 0 || form.processing) return;
    form.user_ids = props.users.map((user) => user.id);
    form.role_id = role.value.id;
    form.post('/admin/users/bulk/roles', { preserveScroll: true, onSuccess: () => (open.value = false) });
}
</script>

<template>
    <FormDialog
        v-model:open="open"
        :title="plural(users.length, 'users.bulk.role_title_one', 'users.bulk.role_title_many')"
        :description="
            plural(users.length, 'users.bulk.role_description_one', 'users.bulk.role_description_many', {
                names: selectionNames(
                    users.map((user) => user.name),
                    t,
                ),
            })
        "
        :close-label="t('core.common.close')"
        :width="560"
        @submit="submit"
    >
        <SearchField
            id="bulk-role-search"
            v-model="search"
            :label="t('users.bulk.search_role')"
            :placeholder="t('users.bulk.search_role')"
        />
        <div class="max-h-[212px] overflow-y-auto">
            <BaseRadioGroup
                v-if="options.length"
                id="bulk-role"
                v-model="roleId"
                :label="t('users.selection.assign_role')"
                :options="options"
                hide-label
                cards
            />
            <p v-else class="px-3 py-2 text-[13px] text-text-muted">{{ t('users.bulk.no_role') }}</p>
        </div>
        <p class="flex items-center gap-2.5 rounded-xl bg-surface-raised p-3 text-xs font-medium">
            <BaseIcon name="info" :size="16" class="shrink-0 text-text-muted" />{{ info }}
        </p>
        <p v-if="form.errors.role_id || form.errors.user_ids" class="text-xs text-danger">
            {{ tr(form.errors.role_id ?? form.errors.user_ids) }}
        </p>
        <template #footer>
            <BaseButton variant="ghost" @click="open = false">{{ t('core.common.cancel') }}</BaseButton>
            <BaseButton type="submit" icon="shield" :disabled="!role || recipients === 0" :loading="form.processing">
                {{
                    plural(
                        role ? recipients : users.length,
                        'users.bulk.role_submit_one',
                        'users.bulk.role_submit_many',
                    )
                }}
            </BaseButton>
        </template>
    </FormDialog>
</template>
