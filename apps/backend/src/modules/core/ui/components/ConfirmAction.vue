<script setup lang="ts">
/**
 * Confirmation puis requête (M43) : la page pose une demande dans `v-model`, la boîte s'ouvre ;
 * « Confirmer » envoie `method` vers `href` et referme la boîte à la fin.
 */
import { router } from '@inertiajs/vue3';
import { computed, ref, watch } from 'vue';

import { ConfirmDialog } from '@app/ui';

import { useTranslate } from '../composables/useLocale';
import type { ConfirmRequest } from './confirm';

const request = defineModel<ConfirmRequest | null>({ default: null });
const { t } = useTranslate();
const processing = ref(false);
// Garde le texte pendant l'animation de fermeture.
const last = ref<ConfirmRequest | null>(null);
watch(request, (value) => {
    if (value) last.value = value;
});
const shown = computed(() => request.value ?? last.value);

const open = computed({
    get: () => request.value !== null,
    set: (value) => {
        if (!value) request.value = null;
    },
});

function confirm() {
    const current = request.value;
    if (!current) return;
    processing.value = true;
    router.visit(current.href, {
        method: current.method ?? 'delete',
        data: current.data,
        preserveScroll: true,
        onFinish: () => {
            processing.value = false;
            request.value = null;
        },
    });
}
</script>

<template>
    <ConfirmDialog
        v-model:open="open"
        :title="shown?.title ?? ''"
        :description="shown?.description"
        :confirm-label="shown?.confirmLabel ?? ''"
        :confirm-icon="shown?.icon"
        :badge-icon="shown?.badgeIcon"
        :badge-tone="shown?.badgeTone"
        :cancel-label="t('core.common.cancel')"
        :expected="shown?.expected"
        :expected-label="shown?.expectedLabel"
        :processing="processing"
        @confirm="confirm"
    />
</template>
