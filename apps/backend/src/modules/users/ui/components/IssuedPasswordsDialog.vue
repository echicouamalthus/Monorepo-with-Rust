<script setup lang="ts">
/**
 * E24 : les mots de passe temporaires, montrés une seule fois (D-114), lus dans le flash
 * `passwords`. Copier, Copier tout, puis « J'ai copié ou transmis ces mots de passe » avant
 * Terminé. En fermant, la page se recharge : ni l'historique ni un retour arrière ne les
 * réaffichent. Après S25, le sous-titre nomme les rôles attribués (maquette « Comptes créés »).
 */
import { router } from '@inertiajs/vue3';
import { computed, ref, watch } from 'vue';

import { BaseButton, BaseCheckbox, BaseIcon, FormDialog } from '@app/ui';

import { useTranslate } from '../../../core/ui/composables/useLocale';
import { useShared } from '../../../core/ui/composables/useShared';

const shared = useShared();
const { t } = useTranslate();
const issued = computed(() => shared.value.flash.passwords);
const open = ref(false);
const acknowledged = ref(false);
const copied = ref<string | null>(null);

watch(
    issued,
    (value) => {
        open.value = Boolean(value?.items.length);
        acknowledged.value = false;
        copied.value = null;
    },
    { immediate: true },
);

const title = computed(() => {
    const items = issued.value?.items ?? [];
    if (issued.value?.context === 'reset') return t('users.passwords.title_reset', { name: items[0]?.name ?? '' });
    return items.length > 1
        ? t('users.passwords.title_created_many', { count: items.length })
        : t('users.passwords.title_created_one');
});

const created = computed(() => issued.value?.context === 'created');
const reset = computed(() => issued.value?.context === 'reset');
const description = computed(() => {
    if (reset.value) {
        const closed = issued.value?.signed_out ?? 0;
        const next = t('users.passwords.reset_next');
        if (closed === 0) return next;
        const sessions =
            closed === 1
                ? t('users.passwords.reset_signed_out_one')
                : t('users.passwords.reset_signed_out_many', { count: closed });
        return `${sessions} ${next}`;
    }
    const roles = issued.value?.roles ?? [];
    if (!created.value || roles.length === 0) return t('users.passwords.description');
    const list = new Intl.ListFormat(shared.value.locale ?? 'fr', { type: 'conjunction' }).format(roles);
    return t(roles.length === 1 ? 'users.passwords.roles_one' : 'users.passwords.roles_many', { roles: list });
});

async function copy(key: string, text: string) {
    await navigator.clipboard.writeText(text);
    copied.value = key;
}

function copyAll() {
    const lines = (issued.value?.items ?? []).map((item) => `${item.email}\t${item.password}`);
    void copy('all', lines.join('\n'));
}

function done() {
    if (acknowledged.value) open.value = false;
}

// Terminé, Échap ou ✕ : la page se recharge sans le flash, les mots de passe ne reviendront pas.
watch(open, (value) => {
    if (!value && issued.value) router.reload();
});
</script>

<template>
    <FormDialog
        v-if="issued"
        v-model:open="open"
        :title="title"
        :description="description"
        :close-label="t('core.common.close')"
        :width="560"
        @submit="done"
    >
        <p role="alert" class="flex gap-2.5 rounded-[12px] bg-warning-soft p-3 text-xs leading-normal font-medium">
            <BaseIcon name="triangle-alert" :size="16" class="mt-px shrink-0 text-warning" />
            {{
                reset
                    ? t('users.passwords.warning_reset')
                    : created
                      ? t('users.passwords.warning_created')
                      : t('users.passwords.warning')
            }}
        </p>
        <div v-for="item in issued.items" :key="item.email" class="flex flex-col gap-2">
            <span class="text-[13px] font-semibold">{{ reset ? t('users.passwords.temporary') : item.email }}</span>
            <div
                class="flex items-center gap-2.5 rounded-control border border-border bg-surface-raised py-2 pr-2 pl-3.5"
            >
                <span class="min-w-0 flex-1 truncate font-mono text-[13px] font-medium">{{ item.password }}</span>
                <BaseButton
                    variant="secondary"
                    :icon="copied === item.email ? 'check' : 'copy'"
                    :aria-label="`${t('users.passwords.copy')} ${item.email}`"
                    @click="copy(item.email, item.password)"
                >
                    {{ copied === item.email ? t('users.passwords.copied') : t('users.passwords.copy') }}
                </BaseButton>
            </div>
        </div>
        <BaseCheckbox
            id="passwords-acknowledged"
            v-model="acknowledged"
            :label="issued.items.length === 1 ? t('users.passwords.acknowledge_one') : t('users.passwords.acknowledge')"
        />
        <template #footer>
            <BaseButton
                v-if="issued.items.length > 1"
                variant="ghost"
                :icon="copied === 'all' ? 'check' : 'copy'"
                @click="copyAll"
            >
                {{ copied === 'all' ? t('users.passwords.copied') : t('users.passwords.copy_all') }}
            </BaseButton>
            <BaseButton type="submit" icon="check" :disabled="!acknowledged">{{
                t('users.passwords.done')
            }}</BaseButton>
        </template>
    </FormDialog>
</template>
