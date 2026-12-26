<script setup lang="ts">
/**
 * `GET /admin/roles/access-requests` (S43, D-120) : les demandes envoyées depuis un écran 403
 * (M06). Onglets « À traiter » (la plus ancienne d'abord) et « Traitées » ; « Traiter » ouvre
 * M45. Atteinte par Ctrl K tant que la cloche n'existe pas (T7-02).
 */
import { router } from '@inertiajs/vue3';
import { computed, ref, watch } from 'vue';

import type { AccessRequestRow, PropsOf } from '@contracts';
import { BaseButton, BaseSelect, RoleTag, SearchField, TableCard, TabsBar, UserCell, tableClasses as c } from '@app/ui';

import Pagination from '../../../../core/ui/components/Pagination.vue';
import { useLocale, useTranslate } from '../../../../core/ui/composables/useLocale';
import { useLastSeen } from '../../../../core/ui/composables/useLastSeen';
import ShellLayout from '../../../../core/ui/layouts/ShellLayout.vue';
import ProcessRequestDialog from '../../components/ProcessRequestDialog.vue';
import { shortDate } from '../../format';

const props = defineProps<PropsOf<'rbac/access_requests/index'>>();

const { t, tr } = useTranslate();
const { locale } = useLocale();
const lastSeen = useLastSeen();
const ALL = 'all';

const pending = computed(() => props.tab !== 'handled');
const query = ref(props.search ?? '');
const resource = ref(props.resource || ALL);
const resourceOptions = computed(() =>
    props.resources.map((option) => ({ value: option.value || ALL, label: t(option.label) })),
);

const tabs = computed(() => [
    // statiques: autorisé — les deux états d'une demande (D-120) sont fixes, pas une liste métier.
    {
        label: t('rbac.access.tab_pending'),
        href: '/admin/roles/access-requests',
        active: pending.value,
        count: props.pending_count,
    },
    {
        label: t('rbac.access.tab_handled'),
        href: '/admin/roles/access-requests?tab=handled',
        active: !pending.value,
        count: props.handled_count,
    },
]);

const subtitle = computed(() =>
    props.pending_count === 1
        ? t('rbac.access.subtitle_one')
        : t('rbac.access.subtitle', { count: props.pending_count }),
);

function applyFilters() {
    router.get(
        '/admin/roles/access-requests',
        {
            ...(pending.value ? {} : { tab: 'handled' }),
            ...(query.value.trim() ? { search: query.value.trim() } : {}),
            ...(resource.value !== ALL ? { resource: resource.value } : {}),
        },
        { preserveState: true, preserveScroll: true, replace: true },
    );
}
let timer: ReturnType<typeof setTimeout> | undefined;
watch(query, () => {
    clearTimeout(timer);
    timer = setTimeout(applyFilters, 300);
});
watch(resource, applyFilters);

const processing = ref<AccessRequestRow | null>(null);
const processOpen = computed({
    get: () => processing.value !== null,
    set: (value: boolean) => {
        if (!value) processing.value = null;
    },
});

const screenOf = (row: AccessRequestRow) => row.screen.map((part) => t(part)).join(' › ');
const statusTone = (status: string) =>
    status === 'granted' ? 'bg-success-soft text-success' : 'bg-danger-soft text-danger';
const statusLabel = (status: string) =>
    status === 'granted' ? t('rbac.access.status_granted') : t('rbac.access.status_refused');
</script>

<template>
    <ShellLayout :title="t('rbac.access.title')" :description="subtitle">
        <div class="mb-6 flex flex-col gap-6">
            <TabsBar :label="t('rbac.access.tabs')" :tabs="tabs" />
            <div class="flex flex-wrap items-center gap-2.5">
                <div class="min-w-64 flex-1">
                    <SearchField
                        id="access-search"
                        v-model="query"
                        :label="t('rbac.access.search')"
                        :placeholder="t('rbac.access.search')"
                    />
                </div>
                <div class="w-56">
                    <BaseSelect
                        id="access-resource"
                        v-model="resource"
                        :options="resourceOptions"
                        :aria-label="t('rbac.access.resource')"
                    />
                </div>
            </div>
        </div>

        <TableCard>
            <table :class="c.table">
                <thead>
                    <tr>
                        <th :class="c.head">{{ t('rbac.access.requester') }}</th>
                        <th :class="c.head">{{ t('rbac.access.right') }}</th>
                        <template v-if="pending">
                            <th :class="c.head">{{ t('rbac.access.message') }}</th>
                            <th :class="c.head">{{ t('rbac.access.current_roles') }}</th>
                            <th :class="c.head">{{ t('rbac.access.received') }}</th>
                            <th :class="c.head"><span class="sr-only">{{ t('core.common.actions') }}</span></th>
                        </template>
                        <template v-else>
                            <th :class="c.head">{{ t('rbac.access.status') }}</th>
                            <th :class="c.head">{{ t('rbac.access.handled_by') }}</th>
                            <th :class="c.head">{{ t('rbac.access.outcome') }}</th>
                            <th :class="c.head">{{ t('rbac.access.handled_at') }}</th>
                        </template>
                    </tr>
                </thead>
                <tbody>
                    <tr v-for="row in requests.data" :key="row.id" :class="c.row">
                        <td :class="c.cell">
                            <UserCell
                                :name="row.requester.name"
                                :email="row.requester.email"
                                :src="row.requester.avatar_url"
                            />
                        </td>
                        <td :class="c.cell">
                            <div v-if="row.right" class="flex flex-col items-start gap-1">
                                <span
                                    class="rounded-pill bg-surface-raised px-2.5 py-1 text-xs font-semibold whitespace-nowrap"
                                >
                                    {{ t(row.right.resource) }} · {{ t(row.right.action) }}
                                </span>
                                <span class="text-xs text-text-muted">{{
                                    t('rbac.access.code_from', { code: row.right.code, screen: screenOf(row) })
                                }}</span>
                            </div>
                            <span v-else class="text-xs text-text-muted">{{ screenOf(row) }}</span>
                        </td>
                        <template v-if="pending">
                            <td :class="c.cell" class="max-w-72">
                                <span v-if="row.message" class="line-clamp-2 text-[13px]">{{ row.message }}</span>
                                <span v-else class="text-[13px] text-text-muted italic">{{
                                    t('rbac.access.no_message')
                                }}</span>
                            </td>
                            <td :class="c.cell">
                                <div class="flex flex-wrap gap-1.5">
                                    <RoleTag v-for="role in row.roles" :key="role">{{ tr(role) }}</RoleTag>
                                    <span v-if="row.roles.length === 0" class="text-xs text-text-muted">{{
                                        t('rbac.access.no_role')
                                    }}</span>
                                </div>
                            </td>
                            <td :class="c.cell" class="text-xs whitespace-nowrap text-text-muted">
                                {{ lastSeen(row.received_at, '') }}
                            </td>
                            <td :class="c.actions">
                                <BaseButton size="sm" variant="secondary" icon="hammer" @click="processing = row">{{
                                    t('rbac.access.process')
                                }}</BaseButton>
                            </td>
                        </template>
                        <template v-else>
                            <td :class="c.cell">
                                <span
                                    class="rounded-pill px-2.5 py-1 text-xs font-semibold whitespace-nowrap"
                                    :class="statusTone(row.status)"
                                    >{{ statusLabel(row.status) }}</span
                                >
                            </td>
                            <td :class="c.cell" class="text-[13px]">{{ row.handled_by ?? '' }}</td>
                            <td :class="c.cell" class="max-w-72">
                                <div class="flex flex-col items-start gap-1">
                                    <RoleTag v-if="row.granted_role">{{ tr(row.granted_role) }}</RoleTag>
                                    <span v-if="row.response_message" class="line-clamp-2 text-xs text-text-muted">{{
                                        row.response_message
                                    }}</span>
                                </div>
                            </td>
                            <td :class="c.cell" class="text-xs whitespace-nowrap text-text-muted">
                                {{ row.handled_at ? shortDate(row.handled_at, locale) : '' }}
                            </td>
                        </template>
                    </tr>
                    <tr v-if="requests.data.length === 0">
                        <td :colspan="6" class="px-2 py-10 text-center text-sm text-text-muted">
                            {{ pending ? t('rbac.access.empty_pending') : t('rbac.access.empty_handled') }}
                        </td>
                    </tr>
                </tbody>
            </table>

            <template #footer>
                <p v-if="pending" class="text-xs text-text-muted">{{ t('rbac.access.footer') }}</p>
                <Pagination
                    :page="requests"
                    :summary="t('rbac.access.range', { from: requests.from, to: requests.to, total: requests.total })"
                />
            </template>
        </TableCard>

        <ProcessRequestDialog v-model:open="processOpen" :request="processing" :can-grant="can_grant" />
    </ShellLayout>
</template>
