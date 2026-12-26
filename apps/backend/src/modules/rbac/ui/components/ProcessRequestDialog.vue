<script setup lang="ts">
/**
 * M45 « Traiter une demande » (S43, D-120) : le demandeur, le droit demandé, puis le rôle à
 * attribuer parmi ceux qui contiennent ce droit (le plus restreint proposé) et un message
 * facultatif, gardé avec la demande. « Refuser » n'attribue rien.
 */
import { useForm } from '@inertiajs/vue3';
import { computed, watch } from 'vue';

import type { AccessRequestRow } from '@contracts';
import { BaseAvatar, BaseButton, BaseSelect, BaseTextarea, BaseTooltip, FormDialog } from '@app/ui';

import { useTranslate } from '../../../core/ui/composables/useLocale';

/** `canGrant` : `rbac.assign` en plus de `rbac.manage` (D-121) ; sans lui on ne peut que refuser. */
const props = defineProps<{ request: AccessRequestRow | null; canGrant: boolean }>();
const open = defineModel<boolean>('open', { default: false });

const { t, tr } = useTranslate();
const form = useForm({ role_id: '', message: '' });

const roleOptions = computed(() =>
    (props.request?.grantable ?? []).map((role, index) => ({
        value: String(role.id),
        label: role.label,
        badge: index === 0 ? t('rbac.access.suggested') : undefined,
    })),
);
const screenName = computed(() => (props.request?.screen ?? []).map((part) => t(part)).join(' › '));
const hint = computed(() => {
    const roles = props.request?.grantable ?? [];
    if (roles.length === 0) return t('rbac.access.no_grantable');
    return roles.length === 1
        ? t('rbac.access.grantable_one', { role: roles[0]!.label })
        : t('rbac.access.grantable_many', { count: roles.length, role: roles[0]!.label });
});

watch(open, (value) => {
    if (!value) return;
    form.reset();
    form.clearErrors();
    form.role_id = props.request?.grantable[0] ? String(props.request.grantable[0].id) : '';
});

const base = computed(() => `/admin/roles/access-requests/${props.request?.id}`);
const done = { preserveScroll: true, onSuccess: () => (open.value = false) };

function grant() {
    if (!props.canGrant) return;
    form.transform((data) => ({
        role_id: data.role_id ? Number(data.role_id) : null,
        message: data.message || null,
    })).post(`${base.value}/grants`, done);
}

function refuse() {
    form.transform((data) => ({ message: data.message || null })).post(`${base.value}/refusals`, done);
}
</script>

<template>
    <FormDialog
        v-model:open="open"
        :title="t('rbac.access.process_title')"
        :description="t('rbac.access.process_desc')"
        :close-label="t('core.common.close')"
        :width="560"
        @submit="grant"
    >
        <template v-if="request">
            <div class="flex flex-col gap-3 rounded-md bg-surface-raised p-4">
                <div class="flex items-center gap-3">
                    <BaseAvatar :name="request.requester.name" :src="request.requester.avatar_url" />
                    <div class="flex min-w-0 flex-col gap-0.5">
                        <span class="truncate text-sm font-semibold">{{ request.requester.name }}</span>
                        <span class="truncate text-xs text-text-muted">{{ request.requester.email }}</span>
                    </div>
                </div>
                <div v-if="request.right" class="flex flex-wrap items-center gap-2">
                    <span class="rounded-pill bg-surface px-2.5 py-1 text-xs font-semibold">
                        {{ t(request.right.resource) }} · {{ t(request.right.action) }}
                    </span>
                    <span class="text-xs text-text-muted">{{
                        t('rbac.access.code_from', { code: request.right.code, screen: screenName })
                    }}</span>
                </div>
                <p v-if="request.message" class="text-[13px] text-text-primary">« {{ request.message }} »</p>
            </div>

            <BaseSelect
                id="process-role"
                v-model="form.role_id"
                :options="roleOptions"
                :label="t('rbac.access.role')"
                :hint="hint"
                :error="tr(form.errors.role_id)"
                :disabled="roleOptions.length === 0"
                :placeholder="t('rbac.access.role_placeholder')"
            />
            <BaseTextarea
                id="process-message"
                v-model="form.message"
                :rows="3"
                :label="t('rbac.access.response')"
                :placeholder="t('rbac.access.response_placeholder')"
                :hint="t('rbac.access.response_hint')"
                :error="tr(form.errors.message)"
            />
        </template>

        <template #footer>
            <BaseButton variant="secondary" icon="ban" :disabled="form.processing" @click="refuse">{{
                t('rbac.access.refuse')
            }}</BaseButton>
            <BaseTooltip v-if="!canGrant" :label="t('rbac.access.grant_denied')">
                <span tabindex="0" class="inline-flex">
                    <BaseButton icon="shield-check" disabled>{{ t('rbac.access.grant') }}</BaseButton>
                </span>
            </BaseTooltip>
            <BaseButton v-else type="submit" icon="shield-check" :loading="form.processing" :disabled="!form.role_id">{{
                t('rbac.access.grant')
            }}</BaseButton>
        </template>
    </FormDialog>
</template>
