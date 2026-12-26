<script setup lang="ts">
/** `GET /admin/blog/authors/create` */
import type { PropsOf } from '@contracts';

import { useTranslate } from '../../../../core/ui/composables/useLocale';
import ShellLayout from '../../../../core/ui/layouts/ShellLayout.vue';
import AuthorForm from '../../components/AuthorForm.vue';

defineProps<PropsOf<'blog/authors/create'>>();

const { t } = useTranslate();
</script>

<template>
    <ShellLayout :title="t('blog.author.new')" :crumbs="[{ label: t('blog.author.new') }]">
        <AuthorForm
            :initial="{ name: '', bio: '', user_id: null }"
            :users="users"
            action="/admin/blog/authors"
            method="post"
            :submit-label="t('core.common.create')"
        />
    </ShellLayout>
</template>
