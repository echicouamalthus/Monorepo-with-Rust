<script setup lang="ts">
/**
 * `GET /admin/audit` (S50) : le journal, filtré par recherche, acteur, famille d'actions et
 * période ; `GET /admin/audit/{id}` ouvre le détail S51 à côté, filtres gardés. « Exporter »
 * (M50) demande `audit.export`. Le journal n'est jamais modifiable.
 */
import { Link, router } from '@inertiajs/vue3';
import { computed, ref, watch } from 'vue';

import type { AuditActor, AuditOption, AuditRow, PropsOf } from '@contracts';
import { BaseAvatar, BaseButton, BaseIcon, BaseSelect, SearchField, TableCard, tableClasses as c } from '@app/ui';

import Pagination from '../../../core/ui/components/Pagination.vue';
import { useLocale, useTranslate } from '../../../core/ui/composables/useLocale';
import ShellLayout from '../../../core/ui/layouts/ShellLayout.vue';
import ExportDialog from '../components/ExportDialog.vue';

const props = defineProps<PropsOf<'audit/index'>>();

const { t, tr } = useTranslate();
const { locale } = useLocale();
/** Une liste Reka refuse la valeur vide : « tous » s'écrit `all` côté écran. */
const ALL = 'all';

const query = ref(props.filters.search ?? '');
const actor = ref(props.filters.actor || ALL);
const action = ref(props.filters.action || ALL);
const period = ref(props.filters.period);
const exporting = ref(false);

const options = (items: AuditOption[]) => items.map((item) => ({ value: item.value || ALL, label: tr(item.label) }));
const actorOptions = computed(() => options(props.actors));
const actionOptions = computed(() => options(props.actions));
const periodOptions = computed(() => options(props.periods));

const periodLabel = computed(() => tr(props.periods.find((item) => item.value === props.filters.period)?.label ?? ''));
const subtitle = computed(() =>
    [
        props.entries.total === 1
            ? t('audit.log.count_one')
            : t('audit.log.count', { count: new Intl.NumberFormat(locale.value).format(props.entries.total) }),
        periodLabel.value.toLowerCase(),
        t('audit.log.retention', { months: props.retention_months }),
        t('audit.log.read_only'),
    ].join(' · '),
);

function applyFilters() {
    router.get(
        '/admin/audit',
        {
            ...(query.value.trim() ? { search: query.value.trim() } : {}),
            ...(actor.value !== ALL ? { actor: actor.value } : {}),
            ...(action.value !== ALL ? { action: action.value } : {}),
            period: period.value,
        },
        { preserveState: true, preserveScroll: true, replace: true },
    );
}
let timer: ReturnType<typeof setTimeout> | undefined;
watch(query, () => {
    clearTimeout(timer);
    timer = setTimeout(applyFilters, 300);
});
watch([actor, action, period], applyFilters);

const date = (iso: string) =>
    new Intl.DateTimeFormat(locale.value, { day: 'numeric', month: 'short', year: 'numeric' }).format(new Date(iso));
const time = (iso: string) =>
    new Intl.DateTimeFormat(locale.value, { hour: '2-digit', minute: '2-digit' }).format(new Date(iso));
const dateTime = (iso: string) =>
    new Intl.DateTimeFormat(locale.value, { dateStyle: 'long', timeStyle: 'medium' }).format(new Date(iso));

const toneClass = (tone: string) =>
    tone === 'danger' ? 'text-danger' : tone === 'warning' ? 'text-warning' : 'text-text-primary';
const actorName = (who: AuditActor) => tr(who.name);

function open(row: AuditRow) {
    router.get(row.url, {}, { preserveState: true, preserveScroll: true });
}
</script>

<template>
    <ShellLayout :title="t('audit.log.title')" :description="subtitle">
        <template #actions>
            <BaseButton v-if="can_export" variant="secondary" icon="download" @click="exporting = true">{{
                t('audit.export.open')
            }}</BaseButton>
        </template>

        <div class="mb-6 flex flex-wrap items-center gap-2.5">
            <div class="min-w-64 flex-1">
                <SearchField
                    id="audit-search"
                    v-model="query"
                    :label="t('audit.log.search')"
                    :placeholder="t('audit.log.search')"
                />
            </div>
            <div class="w-52">
                <BaseSelect
                    id="audit-actor"
                    v-model="actor"
                    :options="actorOptions"
                    :aria-label="t('audit.log.actor')"
                />
            </div>
            <div class="w-52">
                <BaseSelect
                    id="audit-action"
                    v-model="action"
                    :options="actionOptions"
                    :aria-label="t('audit.log.action')"
                />
            </div>
            <div class="w-48">
                <BaseSelect
                    id="audit-period"
                    v-model="period"
                    :options="periodOptions"
                    :aria-label="t('audit.log.period')"
                />
            </div>
        </div>

        <div class="grid items-start gap-6" :class="selected ? 'xl:grid-cols-[minmax(0,1fr)_400px]' : ''">
            <TableCard>
                <table :class="c.table">
                    <thead>
                        <tr>
                            <th :class="c.head">{{ t('audit.log.date') }}</th>
                            <th :class="c.head">{{ t('audit.log.actor') }}</th>
                            <th :class="c.head">{{ t('audit.log.action') }}</th>
                            <th :class="c.head">{{ t('audit.log.ip') }}</th>
                        </tr>
                    </thead>
                    <tbody>
                        <tr
                            v-for="row in entries.data"
                            :key="row.id"
                            :class="[c.row, selected?.id === row.id ? 'bg-accent-soft' : '']"
                            class="cursor-pointer"
                            @click="open(row)"
                        >
                            <td :class="c.cell" class="whitespace-nowrap">
                                <span class="flex flex-col gap-0.5">
                                    <span class="text-[13px] font-semibold">{{ date(row.occurred_at) }}</span>
                                    <span class="text-xs text-text-muted">{{ time(row.occurred_at) }}</span>
                                </span>
                            </td>
                            <td :class="c.cell">
                                <span class="flex items-center gap-2.5 whitespace-nowrap">
                                    <BaseAvatar
                                        v-if="row.actor.kind === 'user'"
                                        size="sm"
                                        :name="actorName(row.actor)"
                                        :src="row.actor.avatar_url"
                                    />
                                    <span
                                        v-else
                                        class="flex size-7 items-center justify-center rounded-full bg-surface-raised text-text-muted"
                                    >
                                        <BaseIcon
                                            :name="row.actor.kind === 'system' ? 'settings' : 'user-x'"
                                            :size="14"
                                        />
                                    </span>
                                    <span class="text-[13px] font-semibold">{{ actorName(row.actor) }}</span>
                                </span>
                            </td>
                            <td :class="c.cell">
                                <Link
                                    :href="row.url"
                                    preserve-state
                                    preserve-scroll
                                    class="flex items-center gap-2.5 text-[13px]"
                                    @click.stop
                                >
                                    <BaseIcon :name="row.icon" :size="16" class="shrink-0 text-text-muted" />
                                    <span>
                                        {{ tr(row.phrase) }}
                                        <strong v-if="row.target" class="font-semibold" :class="toneClass(row.tone)">{{
                                            tr(row.target)
                                        }}</strong>
                                    </span>
                                </Link>
                            </td>
                            <td :class="c.cell" class="font-mono text-xs whitespace-nowrap text-text-muted">
                                {{ row.ip_address ?? '' }}
                            </td>
                        </tr>
                        <tr v-if="entries.data.length === 0">
                            <td colspan="4" class="px-2 py-10 text-center text-sm text-text-muted">
                                {{ t('audit.log.empty') }}
                            </td>
                        </tr>
                    </tbody>
                </table>

                <template #footer>
                    <Pagination
                        :page="entries"
                        :summary="t('audit.log.range', { from: entries.from, to: entries.to, total: entries.total })"
                    />
                </template>
            </TableCard>

            <aside
                v-if="selected"
                class="flex flex-col gap-5 rounded-card border border-accent bg-surface p-6"
                :aria-label="tr(selected.title)"
            >
                <div class="flex items-start justify-between gap-3">
                    <div class="flex items-start gap-3">
                        <span
                            class="flex size-10 shrink-0 items-center justify-center rounded-full bg-accent-soft text-accent"
                        >
                            <BaseIcon :name="selected.icon" :size="18" />
                        </span>
                        <div class="flex flex-col gap-0.5">
                            <h2 class="text-base font-semibold">{{ tr(selected.title) }}</h2>
                            <span class="font-mono text-xs text-text-muted">{{ selected.reference }}</span>
                        </div>
                    </div>
                    <Link
                        :href="selected.close_url"
                        preserve-state
                        preserve-scroll
                        class="rounded-md p-1 text-text-muted transition-colors hover:bg-surface-raised hover:text-text-primary"
                        :aria-label="t('core.common.close')"
                    >
                        <BaseIcon name="x" :size="16" />
                    </Link>
                </div>

                <dl class="flex flex-col gap-3 text-[13px]">
                    <div class="flex gap-3">
                        <dt class="w-24 shrink-0 text-text-muted">{{ t('audit.detail.actor') }}</dt>
                        <dd class="font-semibold">{{ actorName(selected.actor) }}</dd>
                    </div>
                    <div class="flex gap-3">
                        <dt class="w-24 shrink-0 text-text-muted">{{ t('audit.detail.date') }}</dt>
                        <dd>{{ dateTime(selected.occurred_at) }}</dd>
                    </div>
                    <div v-if="selected.ip_address" class="flex gap-3">
                        <dt class="w-24 shrink-0 text-text-muted">{{ t('audit.detail.ip') }}</dt>
                        <dd class="font-mono text-xs">{{ selected.ip_address }}</dd>
                    </div>
                    <div v-if="selected.device" class="flex gap-3">
                        <dt class="w-24 shrink-0 text-text-muted">{{ t('audit.detail.device') }}</dt>
                        <dd>{{ tr(selected.device) }}</dd>
                    </div>
                    <div v-if="selected.resource" class="flex gap-3">
                        <dt class="w-24 shrink-0 text-text-muted">{{ t('audit.detail.resource') }}</dt>
                        <dd>{{ tr(selected.resource) }}</dd>
                    </div>
                </dl>

                <section v-if="selected.changes.length" class="flex flex-col gap-2.5">
                    <h3 class="text-xs font-semibold text-text-muted">
                        {{ t('audit.detail.changes', { count: selected.changes.length }) }}
                    </h3>
                    <div
                        v-for="(change, index) in selected.changes"
                        :key="index"
                        class="flex flex-col gap-1.5 rounded-md bg-surface-raised px-3.5 py-3"
                    >
                        <span class="text-xs font-semibold">{{
                            change.field.map((part) => tr(part)).join(' · ')
                        }}</span>
                        <span class="flex flex-wrap items-center gap-2 text-[13px]">
                            <span class="text-text-muted line-through">{{
                                change.before ? tr(change.before) : t('audit.value.empty')
                            }}</span>
                            <BaseIcon name="arrow-right" :size="14" class="text-text-muted" />
                            <span class="font-semibold">{{
                                change.after ? tr(change.after) : t('audit.value.empty')
                            }}</span>
                        </span>
                    </div>
                </section>

                <BaseButton
                    v-if="selected.open_url && selected.open_label"
                    variant="secondary"
                    icon="external-link"
                    :href="selected.open_url"
                    >{{ tr(selected.open_label) }}</BaseButton
                >
            </aside>
        </div>

        <ExportDialog
            v-if="can_export"
            v-model:open="exporting"
            :filters="filters"
            :periods="periods"
            :counts="export_counts"
            :formats="formats"
        />
    </ShellLayout>
</template>
