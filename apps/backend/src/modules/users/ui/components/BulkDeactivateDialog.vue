<script setup lang="ts">
/**
 * M29 « Désactiver » (D-085), dans la boîte de confirmation M43 : motif de départ obligatoire
 * (Référentiels › Motifs de départ). Son propre compte est exclu, comme les comptes ni actifs ni
 * suspendus. Aucun compte n'est supprimé (D-052) : il reste réactivable.
 */
import { useForm } from '@inertiajs/vue3';
import { computed, watch } from 'vue';

import type { ReferenceOption, UserRow } from '@contracts';
import { BaseSelect, ConfirmDialog } from '@app/ui';

import { useLocale, useTranslate } from '../../../core/ui/composables/useLocale';
import { selectionNames } from '../bulk';
import { referenceLabel } from '../file';

const props = defineProps<{ users: UserRow[]; me: number; reasons: ReferenceOption[] }>();
const open = defineModel<boolean>('open', { default: false });

const { t, tr } = useTranslate();
const { locale } = useLocale();
const form = useForm<{ user_ids: number[]; reason_id: number | null }>({ user_ids: [], reason_id: null });
watch(open, (value) => {
    if (value) {
        form.reset();
        form.clearErrors();
    }
});

const plural = (count: number, one: string, many: string, params: Record<string, unknown> = {}) =>
    t(count === 1 ? one : many, { count, ...params });

const self = computed(() => props.users.some((user) => user.id === props.me));
const eligible = computed(() =>
    props.users.filter((user) => user.id !== props.me && (user.status === 'active' || user.status === 'suspended')),
);
const others = computed(() =>
    props.users.filter((user) => user.id !== props.me && !eligible.value.some((candidate) => candidate.id === user.id)),
);
const names = (users: UserRow[]) =>
    users.length <= 3
        ? new Intl.ListFormat(locale.value, { type: 'conjunction' }).format(users.map((user) => user.name))
        : selectionNames(
              users.map((user) => user.name),
              t,
          );
const description = computed(() => {
    const count = eligible.value.length;
    const parts = [
        count
            ? plural(count, 'users.bulk.deactivate_description_one', 'users.bulk.deactivate_description_many', {
                  names: names(eligible.value),
              })
            : t('users.bulk.nobody'),
    ];
    if (self.value) parts.push(t('users.bulk.deactivate_self'));
    if (others.value.length)
        parts.push(
            plural(others.value.length, 'users.bulk.not_deactivable_one', 'users.bulk.not_deactivable_many', {
                names: names(others.value),
            }),
        );
    if (count) parts.push(plural(count, 'users.bulk.deactivate_tail_one', 'users.bulk.deactivate_tail_many'));
    return parts.join(' ');
});
const reasonOptions = computed(() =>
    props.reasons.map((reason) => ({ value: reason.value, label: referenceLabel(reason, locale.value) })),
);
const reason = computed({
    get: () => (form.reason_id === null ? '' : String(form.reason_id)),
    set: (value: string) => (form.reason_id = value ? Number(value) : null),
});

function confirm() {
    if (!eligible.value.length || form.reason_id === null || form.processing) return;
    form.user_ids = eligible.value.map((user) => user.id);
    form.post('/admin/users/bulk/deactivations', { preserveScroll: true, onSuccess: () => (open.value = false) });
}
</script>

<template>
    <ConfirmDialog
        v-model:open="open"
        :title="plural(eligible.length, 'users.bulk.deactivate_title_one', 'users.bulk.deactivate_title_many')"
        :description="description"
        :confirm-label="
            plural(eligible.length, 'users.bulk.deactivate_submit_one', 'users.bulk.deactivate_submit_many')
        "
        :cancel-label="t('core.common.cancel')"
        badge-icon="trash-2"
        confirm-icon="trash-2"
        :processing="form.processing"
        :disabled="!eligible.length || form.reason_id === null"
        @confirm="confirm"
    >
        <BaseSelect
            id="bulk-deactivate-reason"
            v-model="reason"
            :options="reasonOptions"
            :label="t('users.bulk.departure_reason')"
            :placeholder="t('users.bulk.departure_placeholder')"
            :error="tr(form.errors.reason_id ?? form.errors.user_ids)"
            required
        />
    </ConfirmDialog>
</template>
