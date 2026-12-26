<script setup lang="ts">
/** `GET /admin/blog/posts/create` */
import type { PropsOf } from '@contracts';

import { useTranslate } from '../../../../core/ui/composables/useLocale';
import ShellLayout from '../../../../core/ui/layouts/ShellLayout.vue';
import PostForm from '../../components/PostForm.vue';

defineProps<PropsOf<'blog/posts/create'>>();

const { t } = useTranslate();
</script>

<template>
    <ShellLayout :title="t('blog.post.new')" :crumbs="[{ label: t('blog.post.new') }]">
        <PostForm
            :initial="{
                title: '',
                summary: '',
                content: '',
                author_id: null,
                category_id: null,
                tag_ids: [],
                cover_path: null,
            }"
            :options="options"
            :can-choose-author="can_choose_author"
            action="/admin/blog/posts"
            method="post"
            :submit-label="t('blog.post.create_draft')"
        />
    </ShellLayout>
</template>
