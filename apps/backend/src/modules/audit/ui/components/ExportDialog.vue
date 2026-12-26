<script setup lang="ts">
/**
 * M50 « Exporter le journal » (D-119) : la période (celle de S50 au départ), le format et les
 * adresses IP. Le CSV se télécharge avec les autres filtres de S50 ; le PDF est maquetté mais
 * pas encore disponible : le choisir annonce « Bientôt » et garde le CSV.
 */
import { computed, ref, watch } from 'vue';

import type { AuditFilterState, AuditFormat, AuditOption, AuditPeriodCount } from '@contracts';
import { BaseButton, BaseCheckbox, BaseRadioGroup, BaseSelect, FormDialog } from '@app/ui';

import { useLocale, useTranslate } from '../../../core/ui/composables/useLocale';
import { useSoon } from '../../../core/ui/composables/useSoon';

const props = defineProps<{
    filters: AuditFilterState;
    periods: AuditOption[];
    counts: AuditPeriodCount[];
    formats: AuditFormat[];
}>();
const open = defineModel<boolean>('open', { default: false });

const { t } = useTranslate();
const { locale } = useLocale();
const soon = useSoon();

const period = ref(props.filters.period);
const format = ref('csv');
const withIp = ref(true);

watch(open, (value) => {
    if (!value) return;
    period.value = props.filters.period;
    format.value = props.formats.find((item) => !item.soon)?.value ?? 'csv';
    withIp.value = true;
});
watch(format, (value, previous) => {
    if (props.formats.find((item) => item.value === value)?.soon) {
        soon();
        format.value = previous;
    }
});

const periodOptions = computed(() => props.periods.map((option) => ({ value: option.value, label: t(option.label) })));
const formatOptions = computed(() =>
    props.formats.map((item) => ({
        value: item.value,
        label: item.soon ? `${t(item.label)} · ${t('core.common.soon_badge')}` : t(item.label),
        description: t(item.description),
    })),
);
const count = computed(() => props.counts.find((item) => item.period === period.value)?.count ?? 0);
const countText = computed(() => {
    const formatted = new Intl.NumberFormat(locale.value).format(count.value);
    if (count.value === 0) return t('audit.export.count_none');
    return count.value === 1 ? t('audit.export.count_one') : t('audit.export.count', { count: formatted });
});

function download() {
    const params = new URLSearchParams();
    if (props.filters.search) params.set('search', props.filters.search);
    if (props.filters.actor) params.set('actor', props.filters.actor);
    if (props.filters.action) params.set('action', props.filters.action);
    params.set('period', period.value);
    params.set('ip', withIp.value ? '1' : '0');
    window.location.href = `/admin/audit/export?${params.toString()}`;
    open.value = false;
}
</script>

<template>
    <FormDialog
        v-model:open="open"
        :title="t('audit.export.title')"
        :description="t('audit.export.description')"
        :close-label="t('core.common.close')"
        @submit="download"
    >
        <BaseSelect id="export-period" v-model="period" :options="periodOptions" :label="t('audit.export.period')" />
        <BaseRadioGroup
            id="export-format"
            v-model="format"
            :options="formatOptions"
            :label="t('audit.export.format')"
        />
        <BaseCheckbox
            id="export-ip"
            v-model="withIp"
            :label="t('audit.export.include_ip')"
            :description="t('audit.export.include_ip_hint')"
        />
        <p class="rounded-md bg-surface-raised px-4 py-3 text-[13px] text-text-muted">{{ countText }}</p>

        <template #footer>
            <BaseButton variant="secondary" @click="open = false">{{ t('core.common.cancel') }}</BaseButton>
            <BaseButton type="submit" icon="download" :disabled="count === 0">{{
                t('audit.export.action')
            }}</BaseButton>
        </template>
    </FormDialog>
</template>
