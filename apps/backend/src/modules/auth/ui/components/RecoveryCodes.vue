<script setup lang="ts">
/**
 * Les 10 codes de secours, montrés une seule fois (S06 étape 3, M61 étape 3, M62 « Régénérer ») :
 * grille, « Télécharger » (fichier texte construit dans le navigateur) et, si `copyable`, « Copier ».
 */
import { computed } from 'vue';

import { BaseButton } from '@app/ui';

import { useTranslate } from '../../../core/ui/composables/useLocale';
import { useShared } from '../../../core/ui/composables/useShared';
import { showToast } from '../../../core/ui/composables/useSoon';

const props = defineProps<{ codes: string[]; copyable?: boolean }>();

const shared = useShared();
const { t } = useTranslate();
const app = computed(() => shared.value.name);
const text = computed(() => [t('auth.two_factor.file_title', { app: app.value }), '', ...props.codes, ''].join('\n'));

function download() {
    const url = URL.createObjectURL(new Blob([text.value], { type: 'text/plain;charset=utf-8' }));
    const link = document.createElement('a');
    link.href = url;
    link.download = `${app.value.toLowerCase().replace(/\s+/g, '-')}-codes-de-secours.txt`;
    link.click();
    URL.revokeObjectURL(url);
}

async function copy() {
    await navigator.clipboard?.writeText(props.codes.join('\n'));
    showToast({ title: t('auth.two_factor.copied') });
}
</script>

<template>
    <div class="flex flex-col gap-4">
        <ul
            :aria-label="t('auth.two_factor.codes_list')"
            class="grid grid-cols-2 gap-x-6 gap-y-2 rounded-card bg-surface-raised p-4 font-mono text-sm font-semibold tracking-wider"
        >
            <li v-for="code in codes" :key="code" class="text-center">{{ code }}</li>
        </ul>
        <div class="flex gap-3">
            <BaseButton variant="secondary" icon="download" class="flex-1" @click="download">{{
                t('auth.two_factor.download')
            }}</BaseButton>
            <BaseButton v-if="copyable" variant="secondary" icon="copy" class="flex-1" @click="copy">{{
                t('auth.two_factor.copy')
            }}</BaseButton>
        </div>
    </div>
</template>
