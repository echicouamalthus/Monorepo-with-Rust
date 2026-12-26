<script setup lang="ts">
/** `GET /admin/blog/categories` et `/admin/blog/tags` (`kind`) : même écran, ajout et liste en carte. */
import { useForm } from '@inertiajs/vue3';
import { computed, ref } from 'vue';

import type { PropsOf, TermRow } from '@contracts';
import { BaseButton, BaseIconButton, BaseInput, EmptyState, TableCard, tableClasses as c } from '@app/ui';

import ConfirmAction from '../../../core/ui/components/ConfirmAction.vue';
import type { ConfirmRequest } from '../../../core/ui/components/confirm';
import { useTranslate } from '../../../core/ui/composables/useLocale';
import ShellLayout from '../../../core/ui/layouts/ShellLayout.vue';

const props = defineProps<PropsOf<'blog/taxonomy'>>();

const { t, tr } = useTranslate();
const base = computed(() => `/admin/blog/${props.kind}`);
const placeholder = computed(() =>
    props.kind === 'categories' ? t('blog.taxonomy.new_category') : t('blog.taxonomy.new_tag'),
);
const form = useForm({ name: '' });
const confirm = ref<ConfirmRequest | null>(null);

function add() {
    form.post(base.value, { preserveScroll: true, onSuccess: () => form.reset() });
}

function remove(item: TermRow) {
    confirm.value = {
        title: t('blog.taxonomy.delete_title', { name: item.name }),
        description: t('blog.taxonomy.delete_description'),
        confirmLabel: t('core.common.delete'),
        href: `${base.value}/${item.id}`,
    };
}
</script>

<template>
    <ShellLayout :title="tr(title)">
        <TableCard class="max-w-3xl">
            <template #filters>
                <form class="flex w-full max-w-md items-start gap-2.5" @submit.prevent="add">
                    <div class="flex-1">
                        <BaseInput
                            id="name"
                            v-model="form.name"
                            :placeholder="placeholder"
                            :aria-label="placeholder"
                            :error="tr(form.errors.name)"
                        />
                    </div>
                    <BaseButton type="submit" icon="plus" :loading="form.processing">{{
                        t('core.common.add')
                    }}</BaseButton>
                </form>
            </template>

            <EmptyState v-if="items.length === 0" :title="t('blog.taxonomy.empty')" icon="scroll-text" />
            <table v-else :class="c.table">
                <thead>
                    <tr>
                        <th :class="c.head">{{ t('blog.taxonomy.name') }}</th>
                        <th :class="c.head">{{ t('blog.taxonomy.posts') }}</th>
                        <th :class="c.head"><span class="sr-only">{{ t('core.common.actions') }}</span></th>
                    </tr>
                </thead>
                <tbody>
                    <tr v-for="item in items" :key="item.id" :class="c.row">
                        <td :class="c.cell">
                            <span class="flex flex-col gap-0.5">
                                <span class="text-sm font-semibold">{{ item.name }}</span>
                                <code class="text-xs text-text-muted">{{ item.slug }}</code>
                            </span>
                        </td>
                        <td :class="c.cell">{{ item.posts_count }}</td>
                        <td :class="c.actions">
                            <BaseIconButton
                                icon="trash-2"
                                variant="ghost"
                                size="sm"
                                :label="t('blog.taxonomy.delete', { name: item.name })"
                                @click="remove(item)"
                            />
                        </td>
                    </tr>
                </tbody>
            </table>
        </TableCard>

        <ConfirmAction v-model="confirm" />
    </ShellLayout>
</template>
