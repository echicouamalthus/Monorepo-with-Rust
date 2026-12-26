<script setup lang="ts">
/** `GET /admin/blog/posts` : tous les articles en carte de liste, recherche, filtre de statut, menu ⋯. */
import { router } from '@inertiajs/vue3';
import { computed, ref, watch } from 'vue';

import type { PostRow, PropsOf } from '@contracts';
import {
    ActionMenu,
    ActionMenuItem,
    BaseBadge,
    BaseButton,
    BaseSelect,
    EmptyState,
    SearchField,
    TableCard,
    tableClasses as c,
} from '@app/ui';

import ConfirmAction from '../../../../core/ui/components/ConfirmAction.vue';
import type { ConfirmRequest } from '../../../../core/ui/components/confirm';
import Pagination from '../../../../core/ui/components/Pagination.vue';
import { useTranslate } from '../../../../core/ui/composables/useLocale';
import { useCan } from '../../../../core/ui/composables/useShared';
import ShellLayout from '../../../../core/ui/layouts/ShellLayout.vue';
import { useFormatDate } from '../../format';

const props = defineProps<PropsOf<'blog/posts/index'>>();

const { t, tr } = useTranslate();
const formatDate = useFormatDate();
const canWrite = useCan('blog.write');
const query = ref(props.search ?? '');
const state = ref(props.status);
const confirm = ref<ConfirmRequest | null>(null);
const statusChoices = computed(() => props.status_options.map((option) => ({ ...option, label: tr(option.label) })));
const filtered = computed(() => Boolean(props.search) || props.status !== props.status_options[0]?.value);

let timer: ReturnType<typeof setTimeout> | undefined;
watch(query, () => {
    clearTimeout(timer);
    timer = setTimeout(filter, 300);
});
watch(state, filter);

function filter() {
    router.get(
        '/admin/blog/posts',
        { ...(query.value ? { search: query.value } : {}), status: state.value },
        { preserveState: true, replace: true },
    );
}

function reset() {
    query.value = '';
    state.value = props.status_options[0]?.value ?? state.value;
}

function publish(post: PostRow) {
    confirm.value = {
        title: t('blog.post.publish_title', { title: post.title }),
        description: t('blog.post.publish_description'),
        confirmLabel: t('blog.post.publish_now'),
        icon: 'send',
        href: `/admin/blog/posts/${post.id}/publication`,
        method: 'post',
    };
}

function remove(post: PostRow) {
    confirm.value = {
        title: t('blog.post.delete_title', { title: post.title }),
        description: t('blog.post.delete_description'),
        confirmLabel: t('core.common.delete'),
        href: `/admin/blog/posts/${post.id}`,
    };
}
</script>

<template>
    <ShellLayout :title="t('blog.post.list_title')" :description="t('blog.post.subtitle')">
        <template #actions>
            <BaseButton v-if="canWrite" href="/admin/blog/posts/create" icon="plus">{{
                t('blog.post.new')
            }}</BaseButton>
        </template>

        <TableCard>
            <template #filters>
                <form class="w-full max-w-sm flex-1" role="search" @submit.prevent="filter">
                    <SearchField
                        id="search"
                        v-model="query"
                        :label="t('blog.post.search_placeholder')"
                        :placeholder="t('blog.post.search_placeholder')"
                    />
                </form>
                <div class="w-[170px]">
                    <BaseSelect
                        id="status"
                        v-model="state"
                        :options="statusChoices"
                        :aria-label="t('blog.post.status')"
                    />
                </div>
            </template>

            <EmptyState
                v-if="posts.data.length === 0"
                :title="filtered ? t('blog.post.no_match') : t('blog.post.empty')"
                :description="filtered ? t('blog.post.no_match_hint') : undefined"
                :icon="filtered ? 'search-x' : 'newspaper'"
            >
                <BaseButton v-if="filtered" variant="ghost" size="sm" @click="reset">{{
                    t('core.common.reset')
                }}</BaseButton>
            </EmptyState>
            <table v-else :class="c.table">
                <thead>
                    <tr>
                        <th :class="c.head">{{ t('blog.post.title') }}</th>
                        <th :class="c.head">{{ t('blog.post.author') }}</th>
                        <th :class="c.head">{{ t('blog.post.category') }}</th>
                        <th :class="c.head">{{ t('blog.post.status') }}</th>
                        <th :class="c.head"><span class="sr-only">{{ t('core.common.actions') }}</span></th>
                    </tr>
                </thead>
                <tbody>
                    <tr v-for="post in posts.data" :key="post.id" :class="c.row">
                        <td :class="[c.cell, 'text-sm font-semibold']">{{ post.title }}</td>
                        <td :class="[c.cell, 'text-text-muted']">{{ post.author }}</td>
                        <td :class="[c.cell, 'text-text-muted']">{{ post.category ?? '—' }}</td>
                        <td :class="c.cell">
                            <BaseBadge v-if="post.published_at" variant="success" dot>
                                {{ t('blog.post.published_on', { date: formatDate(post.published_at) }) }}
                            </BaseBadge>
                            <BaseBadge v-else dot>{{ t('blog.post.draft') }}</BaseBadge>
                        </td>
                        <td :class="c.actions">
                            <ActionMenu
                                v-if="post.can.update || (post.can.publish && !post.published_at) || post.can.delete"
                                :label="t('blog.post.row_actions', { title: post.title })"
                            >
                                <ActionMenuItem
                                    v-if="post.can.update"
                                    :href="`/admin/blog/posts/${post.id}/edit`"
                                    icon="pencil"
                                >
                                    {{ t('core.common.edit') }}
                                </ActionMenuItem>
                                <ActionMenuItem
                                    v-if="post.can.publish && !post.published_at"
                                    icon="send"
                                    @select="publish(post)"
                                >
                                    {{ t('blog.post.publish') }}
                                </ActionMenuItem>
                                <ActionMenuItem v-if="post.can.delete" icon="trash-2" danger @select="remove(post)">
                                    {{ t('core.common.delete') }}
                                </ActionMenuItem>
                            </ActionMenu>
                        </td>
                    </tr>
                </tbody>
            </table>

            <template #footer><Pagination :page="posts" /></template>
        </TableCard>

        <ConfirmAction v-model="confirm" />
    </ShellLayout>
</template>
