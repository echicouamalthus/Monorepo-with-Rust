<script setup lang="ts">
/**
 * M06 « Demander l'accès » (écran 403, D-120) : le droit qui manque et le rôle actuel, puis un
 * message facultatif. La demande part vers les administrateurs des rôles (S43) ; elle n'ouvre
 * aucun droit tant qu'un rôle n'est pas attribué.
 */
import { useForm } from '@inertiajs/vue3';
import { computed, watch } from 'vue';

import type { DeniedScreen } from '@contracts';
import { BaseButton, BaseTextarea, FormDialog } from '@app/ui';

import { useTranslate } from '../composables/useLocale';

const props = defineProps<{ denied: DeniedScreen }>();
const emit = defineEmits<{ sent: [] }>();
const open = defineModel<boolean>('open', { default: false });

const { t, tr } = useTranslate();
const form = useForm({ capability: '', path: '', screen: '', message: '' });

const screenName = computed(() =>
    props.denied.screen
        .split('|')
        .map((part) => t(part))
        .join(' › '),
);
const roles = computed(() =>
    props.denied.roles.length ? props.denied.roles.join(', ') : t('core.denied.no_role_short'),
);

watch(open, (value) => {
    if (!value) return;
    form.reset();
    form.clearErrors();
});

function submit() {
    form.capability = props.denied.capability;
    form.path = props.denied.path;
    form.screen = props.denied.screen;
    form.post('/access-requests', {
        preserveScroll: true,
        preserveState: true,
        onSuccess: () => {
            open.value = false;
            emit('sent');
        },
    });
}
</script>

<template>
    <FormDialog
        v-model:open="open"
        :title="t('core.denied.request_title', { screen: screenName })"
        :description="t('core.denied.request_desc')"
        :close-label="t('core.common.close')"
        @submit="submit"
    >
        <dl class="flex flex-col gap-2.5 rounded-md bg-surface-raised p-4 text-[13px]">
            <div class="flex items-center gap-2">
                <dt class="w-28 shrink-0 text-xs font-medium text-text-muted">{{ t('core.denied.missing') }}</dt>
                <dd class="flex min-w-0 flex-wrap items-center gap-2">
                    <span class="rounded-sm bg-surface px-2 py-0.5 text-xs font-semibold">
                        {{ t(denied.resource) }} · {{ t(denied.permission) }}
                    </span>
                    <span class="text-xs text-text-muted">{{
                        t('core.denied.code_from', { code: denied.capability, screen: screenName })
                    }}</span>
                </dd>
            </div>
            <div class="flex items-center gap-2">
                <dt class="w-28 shrink-0 text-xs font-medium text-text-muted">{{ t('core.denied.your_roles') }}</dt>
                <dd>{{ roles }}</dd>
            </div>
        </dl>
        <BaseTextarea
            id="access-message"
            v-model="form.message"
            :rows="3"
            :label="t('core.denied.message')"
            :placeholder="t('core.denied.message_placeholder')"
            :hint="t('core.denied.message_hint')"
            :error="tr(form.errors.message) || tr(form.errors.capability)"
        />
        <template #footer>
            <BaseButton variant="secondary" @click="open = false">{{ t('core.common.cancel') }}</BaseButton>
            <BaseButton type="submit" icon="send" :loading="form.processing">{{ t('core.denied.send') }}</BaseButton>
        </template>
    </FormDialog>
</template>
