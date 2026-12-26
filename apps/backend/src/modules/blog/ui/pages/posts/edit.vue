<script setup lang="ts">
/** `GET /admin/blog/posts/{id}/edit` : l'article, son statut et sa publication. */
import { Link, router } from '@inertiajs/vue3';
import { computed } from 'vue';

import type { PropsOf } from '@contracts';
import { BaseButton } from '@app/ui';

import { useTranslate } from '../../../../core/ui/composables/useLocale';
import ShellLayout from '../../../../core/ui/layouts/ShellLayout.vue';
import PostForm from '../../components/PostForm.vue';
import { useFormatDate } from '../../format';

const props = defineProps<PropsOf<'blog/posts/edit'>>();

const { t } = useTranslate();
const formatDate = useFormatDate();
const publication = computed(() => `/admin/blog/posts/${props.post.id}/publication`);

function publish() {
    router.post(publication.value, {}, { preserveScroll: true });
}

function unpublish() {
    router.delete(publication.value, { preserveScroll: true });
}
</script>

<template>
    <ShellLayout :title="post.title" :crumbs="[{ label: post.title }]">
        <template v-if="can_publish" #actions>
            <BaseButton v-if="post.published_at" variant="secondary" @click="unpublish">
                {{ t('blog.post.unpublish') }}
            </BaseButton>
            <BaseButton v-else @click="publish">{{ t('blog.post.publish') }}</BaseButton>
        </template>

        <p class="mb-4 text-sm text-text-muted">
            <template v-if="post.published_at">
                {{ t('blog.post.published_on', { date: formatDate(post.published_at) }) }} ·
                <Link :href="`/blog/${post.slug}`" class="text-text-primary underline underline-offset-4">
                    {{ t('blog.post.view') }}
                </Link>
            </template>
            <template v-else>{{ t('blog.post.draft_hint') }}</template>
        </p>
        <PostForm
            :initial="{
                title: post.title,
                summary: post.summary ?? '',
                content: post.content,
                author_id: post.author_id,
                category_id: post.category_id,
                tag_ids: post.tag_ids,
                cover_path: post.cover_path,
            }"
            :cover-url="post.cover_url"
            :options="options"
            :can-choose-author="can_choose_author"
            :action="`/admin/blog/posts/${post.id}`"
            method="put"
            :submit-label="t('core.common.save')"
        />
    </ShellLayout>
</template>
