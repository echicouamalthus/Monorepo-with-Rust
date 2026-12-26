<script setup lang="ts">
/**
 * M21 : suspendre un compte. Motif (Référentiels › Motifs de suspension), réactivation manuelle
 * ou à une date (délais proposés par le serveur), note interne, « Prévenir par email » coché par
 * défaut. Les sessions sont toujours fermées : la case est cochée et figée. Un responsable d'équipe
 * (maquette jusqu'à U4) déclenche le rappel de désigner un remplaçant.
 */
import { useForm } from '@inertiajs/vue3';
import { computed, watch } from 'vue';

import type { UserFile } from '@contracts';
import { BaseButton, BaseCheckbox, BaseIcon, BaseSelect, BaseTextarea, FormDialog } from '@app/ui';

import { useLocale, useTranslate } from '../../../core/ui/composables/useLocale';
import { referenceLabel } from '../file';

const props = defineProps<{ file: UserFile }>();
const open = defineModel<boolean>('open', { default: false });

const { t, tr } = useTranslate();
const { locale } = useLocale();
const form = useForm<{ reason_id: number | null; reactivation: string; comment: string; notify: boolean }>({
    reason_id: null,
    reactivation: 'manual',
    comment: '',
    notify: true,
});
watch(open, (value) => {
    if (value) {
        form.reset();
        form.clearErrors();
    }
});

const reasons = computed(() =>
    (props.file.suspension?.reasons ?? []).map((reason) => ({
        value: reason.value,
        label: referenceLabel(reason, locale.value),
    })),
);
// « Automatique le 2 mars 2027 » : le délai `days_N` devient la date de réactivation.
const reactivations = computed(() =>
    (props.file.suspension?.reactivations ?? []).map((option) => {
        const days = /^days_(\d+)$/.exec(option.value)?.[1];
        if (!days) return { ...option, label: tr(option.label) };
        const date = new Date(Date.now() + Number(days) * 86_400_000);
        return {
            ...option,
            label: t('users.suspend.auto_on', {
                date: date.toLocaleDateString(locale.value, { day: 'numeric', month: 'long', year: 'numeric' }),
            }),
        };
    }),
);
const reason = computed({
    get: () => (form.reason_id === null ? '' : String(form.reason_id)),
    set: (value: string) => (form.reason_id = value ? Number(value) : null),
});
const sessions = computed(() => props.file.sessions.length);
// Le motif est obligatoire : sans lui, rien ne part.
const userError = computed(() => (form.errors as Record<string, string | undefined>).user);
const ready = computed(() => form.reason_id !== null && !form.processing);

function submit() {
    if (!ready.value) return;
    form.transform((data) => ({ ...data, comment: data.comment.trim() || null })).post(
        `/admin/users/${props.file.id}/suspension`,
        { preserveScroll: true, onSuccess: () => (open.value = false) },
    );
}
</script>

<template>
    <FormDialog
        v-model:open="open"
        :title="t('users.suspend.title', { name: file.name })"
        :description="t('users.suspend.description')"
        :close-label="t('core.common.close')"
        @submit="submit"
    >
        <BaseSelect
            id="suspend-reason"
            v-model="reason"
            :options="reasons"
            :label="t('users.suspend.reason')"
            :placeholder="t('users.suspend.reason_placeholder')"
            :hint="t('users.suspend.reason_hint')"
            :error="tr(form.errors.reason_id)"
            required
        />
        <BaseSelect
            id="suspend-reactivation"
            v-model="form.reactivation"
            :options="reactivations"
            :label="t('users.suspend.reactivation')"
            :error="tr(form.errors.reactivation)"
        />
        <BaseTextarea
            id="suspend-comment"
            v-model="form.comment"
            :label="t('users.suspend.comment')"
            :rows="3"
            :error="tr(form.errors.comment)"
        />
        <div class="flex flex-col gap-2.5">
            <BaseCheckbox
                id="suspend-sign-out"
                :model-value="true"
                disabled
                :label="
                    sessions > 1
                        ? t('users.suspend.sign_out_many', { count: sessions })
                        : t('users.suspend.sign_out_one')
                "
            />
            <BaseCheckbox
                id="suspend-notify"
                v-model="form.notify"
                :label="t('users.suspend.notify', { name: file.first_name })"
            />
        </div>
        <p
            v-if="file.team?.lead"
            class="flex items-start gap-2.5 rounded-xl bg-warning-soft px-4 py-3 text-[13px] text-text-primary"
        >
            <BaseIcon name="triangle-alert" :size="16" class="mt-0.5 shrink-0 text-warning" />
            {{ t('users.suspend.team_lead', { name: file.first_name, team: file.team.name }) }}
        </p>
        <p v-if="userError" class="text-xs text-danger">{{ tr(userError) }}</p>
        <template #footer>
            <BaseButton variant="ghost" @click="open = false">{{ t('core.common.cancel') }}</BaseButton>
            <BaseButton type="submit" variant="danger" icon="ban" :disabled="!ready" :loading="form.processing">
                {{ t('users.suspend.submit') }}
            </BaseButton>
        </template>
    </FormDialog>
</template>
