<script setup lang="ts">
/** `GET /admin/blog/authors` : les auteurs, leur compte et leurs articles, menu ⋯ par ligne. */
import { ref } from 'vue';

import type { AuthorRow, PropsOf } from '@contracts';
import { ActionMenu, ActionMenuItem, BaseButton, EmptyState, TableCard, UserCell, tableClasses as c } from '@app/ui';

import ConfirmAction from '../../../../core/ui/components/ConfirmAction.vue';
import type { ConfirmRequest } from '../../../../core/ui/components/confirm';
import { useTranslate } from '../../../../core/ui/composables/useLocale';
import ShellLayout from '../../../../core/ui/layouts/ShellLayout.vue';

defineProps<PropsOf<'blog/authors/index'>>();

const { t } = useTranslate();
const confirm = ref<ConfirmRequest | null>(null);

function remove(author: AuthorRow) {
    confirm.value = {
        title: t('blog.author.delete_title', { name: author.name }),
        description: t('blog.author.delete_description'),
        confirmLabel: t('core.common.delete'),
        href: `/admin/blog/authors/${author.id}`,
    };
}
</script>

<template>
    <ShellLayout :title="t('blog.author.list_title')" :description="t('blog.author.subtitle')">
        <template #actions>
            <BaseButton href="/admin/blog/authors/create" icon="plus">{{ t('blog.author.new') }}</BaseButton>
        </template>

        <TableCard>
            <EmptyState v-if="authors.length === 0" :title="t('blog.author.empty')" icon="users" />
            <table v-else :class="c.table">
                <thead>
                    <tr>
                        <th :class="c.head">{{ t('blog.author.author') }}</th>
                        <th :class="c.head">{{ t('blog.author.posts') }}</th>
                        <th :class="c.head"><span class="sr-only">{{ t('core.common.actions') }}</span></th>
                    </tr>
                </thead>
                <tbody>
                    <tr v-for="author in authors" :key="author.id" :class="c.row">
                        <td :class="c.cell">
                            <UserCell
                                :name="author.name"
                                :email="author.user ? author.user.email : t('blog.author.guest')"
                            />
                        </td>
                        <td :class="c.cell">{{ author.posts_count }}</td>
                        <td :class="c.actions">
                            <ActionMenu :label="t('blog.author.row_actions', { name: author.name })">
                                <ActionMenuItem :href="`/admin/blog/authors/${author.id}/edit`" icon="pencil">
                                    {{ t('core.common.edit') }}
                                </ActionMenuItem>
                                <ActionMenuItem
                                    v-if="author.posts_count === 0"
                                    icon="trash-2"
                                    danger
                                    @select="remove(author)"
                                >
                                    {{ t('core.common.delete') }}
                                </ActionMenuItem>
                            </ActionMenu>
                        </td>
                    </tr>
                </tbody>
            </table>
        </TableCard>

        <ConfirmAction v-model="confirm" />
    </ShellLayout>
</template>
