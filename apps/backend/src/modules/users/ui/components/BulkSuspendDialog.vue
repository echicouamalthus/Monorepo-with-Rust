<script setup lang="ts">
/**
 * M29 « Suspendre » : les choix de M21 pour chaque compte actif de la sélection. Son propre
 * compte et les comptes non actifs sont exclus, et la fenêtre le dit (RG-09). Les sessions sont
 * toujours fermées par une suspension : la case est cochée et figée.
 */
import { useForm } from '@inertiajs/vue3';
import { computed, watch } from 'vue';

import type { SuspensionOptions, UserRow } from '@contracts';
import { BaseButton, BaseCheckbox, BaseIcon, BaseSelect, FormDialog } from '@app/ui';

import { useLocale, useTranslate } from '../../../core/ui/composables/useLocale';
import { selectionNames } from '../bulk';
import { referenceLabel } from '../file';

const props = defineProps<{ users: UserRow[]; me: number; options: SuspensionOptions }>();
const open = defineModel<boolean>('open', { default: false });

const { t, tr } = useTranslate();
const { locale } = useLocale();
const form = useForm<{ user_ids: number[]; reason_id: number | null; reactivation: string; notify: boolean }>({
    user_ids: [],
    reason_id: null,
    reactivation: 'manual',
    notify: true,
});
watch(open, (value) => {
    if (value) {
        form.reset();
        form.clearErrors();
    }
});

const plural = (count: number, one: string, many: string, params: Record<string, unknown> = {}) =>
    t(count === 1 ? one : many, { count, ...params });

const self = computed(() => props.users.find((user) => user.id === props.me));
const eligible = computed(() => props.users.filter((user) => user.id !== props.me && user.status === 'active'));
const inactive = computed(() => props.users.filter((user) => user.id !== props.me && user.status !== 'active'));
const reasons = computed(() =>
    props.options.reasons.map((reason) => ({ value: reason.value, label: referenceLabel(reason, locale.value) })),
);
const reactivations = computed(() =>
    props.options.reactivations.map((option) => ({ ...option, label: tr(option.label) })),
);
const reason = computed({
    get: () => (form.reason_id === null ? '' : String(form.reason_id)),
    set: (value: string) => (form.reason_id = value ? Number(value) : null),
});
const ready = computed(() => eligible.value.length > 0 && form.reason_id !== null && !form.processing);

function submit() {
    if (!ready.value) return;
    form.user_ids = eligible.value.map((user) => user.id);
    form.post('/admin/users/bulk/suspensions', { preserveScroll: true, onSuccess: () => (open.value = false) });
}
</script>

<template>
    <FormDialog
        v-model:open="open"
        :title="plural(eligible.length, 'users.bulk.suspend_title_one', 'users.bulk.suspend_title_many')"
        :description="
            plural(eligible.length, 'users.bulk.suspend_description_one', 'users.bulk.suspend_description_many')
        "
        :close-label="t('core.common.close')"
        :width="560"
        @submit="submit"
    >
        <ul v-if="eligible.length" class="flex flex-wrap gap-1.5">
            <li
                v-for="user in eligible"
                :key="user.id"
                class="rounded-pill bg-surface-raised py-[5px] pr-1.5 pl-3 text-[13px] leading-4 font-medium"
            >
                {{ user.name }}
            </li>
        </ul>
        <p v-if="self" class="flex items-center gap-2.5 rounded-xl bg-warning-soft p-3 text-xs font-medium">
            <BaseIcon name="triangle-alert" :size="16" class="shrink-0 text-warning" />
            {{ t('users.bulk.self_excluded', { name: self.name }) }}
        </p>
        <p v-if="inactive.length" class="flex items-center gap-2.5 rounded-xl bg-warning-soft p-3 text-xs font-medium">
            <BaseIcon name="triangle-alert" :size="16" class="shrink-0 text-warning" />
            {{
                plural(inactive.length, 'users.bulk.not_active_one', 'users.bulk.not_active_many', {
                    names: selectionNames(
                        inactive.map((user) => user.name),
                        t,
                    ),
                })
            }}
        </p>
        <p v-if="eligible.length === 0" class="text-[13px] text-text-muted">{{ t('users.bulk.nobody') }}</p>
        <BaseSelect
            id="bulk-suspend-reason"
            v-model="reason"
            :options="reasons"
            :label="t('users.suspend.reason')"
            :placeholder="t('users.suspend.reason_placeholder')"
            :hint="t('users.suspend.reason_hint')"
            :error="tr(form.errors.reason_id)"
            required
        />
        <BaseSelect
            id="bulk-suspend-reactivation"
            v-model="form.reactivation"
            :options="reactivations"
            :label="t('users.suspend.reactivation')"
            :error="tr(form.errors.reactivation)"
        />
        <BaseCheckbox id="bulk-suspend-sign-out" :model-value="true" :label="t('users.bulk.sign_out')" disabled />
        <BaseCheckbox id="bulk-suspend-notify" v-model="form.notify" :label="t('users.bulk.notify')" />
        <template #footer>
            <BaseButton variant="ghost" @click="open = false">{{ t('core.common.cancel') }}</BaseButton>
            <BaseButton type="submit" variant="danger" icon="ban" :disabled="!ready" :loading="form.processing">
                {{ plural(eligible.length, 'users.bulk.suspend_submit_one', 'users.bulk.suspend_submit_many') }}
            </BaseButton>
        </template>
    </FormDialog>
</template>
