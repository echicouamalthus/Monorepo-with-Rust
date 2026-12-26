<script setup lang="ts">
/**
 * Le sélecteur « Méthode » de S06 et M61 (D-118) : les méthodes viennent du serveur. Celles qui
 * ne sont pas encore disponibles (e-mail, SMS) portent « Bientôt » et annoncent leur lot au lieu
 * d'être choisies.
 */
import type { TwoFactorMethod } from '@contracts';
import { BaseSelect } from '@app/ui';
import { computed, ref } from 'vue';

import { useTranslate } from '../../../core/ui/composables/useLocale';
import { useSoon } from '../../../core/ui/composables/useSoon';

const props = defineProps<{ id: string; methods: TwoFactorMethod[] }>();

const { t } = useTranslate();
const soon = useSoon();
const chosen = ref(props.methods.find((method) => !method.soon)?.value ?? '');

const options = computed(() =>
    props.methods.map((method) => ({
        value: method.value,
        label: t(method.label),
        icon: method.icon,
        badge: method.soon ? t('core.common.soon_badge') : undefined,
    })),
);

const model = computed({
    get: () => chosen.value,
    set: (value: string) => {
        if (props.methods.find((method) => method.value === value)?.soon) {
            soon();
            return;
        }
        chosen.value = value;
    },
});
</script>

<template>
    <BaseSelect
        :id="id"
        v-model="model"
        :options="options"
        :label="t('auth.two_factor.method')"
        :hint="t('auth.two_factor.method_hint')"
    />
</template>
