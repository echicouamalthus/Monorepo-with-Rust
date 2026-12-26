<script setup lang="ts">
/** `GET /blog` : les articles publiés, en cartes. */
import { Link } from '@inertiajs/vue3';

import type { PropsOf } from '@contracts';
import { EmptyState } from '@app/ui';

import Pagination from '../../../../core/ui/components/Pagination.vue';
import { useTranslate } from '../../../../core/ui/composables/useLocale';
import ShellLayout from '../../../../core/ui/layouts/ShellLayout.vue';
import { useFormatDate } from '../../format';

defineProps<PropsOf<'blog/articles/index'>>();

const { t } = useTranslate();
const formatDate = useFormatDate();
</script>

<template>
    <ShellLayout :title="t('blog.article.list_title')">
        <div v-if="posts.data.length === 0" class="rounded-card bg-surface p-6">
            <EmptyState :title="t('blog.article.empty')" icon="newspaper" />
        </div>
        <div v-else class="grid gap-6 sm:grid-cols-2">
            <Link
                v-for="post in posts.data"
                :key="post.slug"
                :href="`/blog/${post.slug}`"
                class="overflow-hidden rounded-card bg-surface transition-colors duration-150 hover:bg-surface-raised"
            >
                <img v-if="post.cover_url" :src="post.cover_url" alt="" class="h-40 w-full object-cover" />
                <div class="flex flex-col gap-2 p-5">
                    <p class="text-xs text-text-muted">
                        <template v-if="post.category">{{ post.category }} · </template>
                        {{ formatDate(post.published_at) }} · {{ post.author }}
                    </p>
                    <h2 class="text-lg font-semibold">{{ post.title }}</h2>
                    <p v-if="post.summary" class="text-sm text-text-muted">{{ post.summary }}</p>
                </div>
            </Link>
        </div>

        <Pagination :page="posts" class="mt-6" />
    </ShellLayout>
</template>
