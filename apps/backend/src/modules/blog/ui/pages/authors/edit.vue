<script setup lang="ts">
/** `GET /admin/blog/authors/{id}/edit` */
import type { PropsOf } from '@contracts';

import { useTranslate } from '../../../../core/ui/composables/useLocale';
import ShellLayout from '../../../../core/ui/layouts/ShellLayout.vue';
import AuthorForm from '../../components/AuthorForm.vue';

defineProps<PropsOf<'blog/authors/edit'>>();

const { t } = useTranslate();
</script>

<template>
    <ShellLayout :title="t('blog.author.edit_title', { name: author.name })" :crumbs="[{ label: author.name }]">
        <AuthorForm
            :initial="{ name: author.name, bio: author.bio ?? '', user_id: author.user_id }"
            :users="users"
            :action="`/admin/blog/authors/${author.id}`"
            method="put"
            :submit-label="t('core.common.save')"
        />
    </ShellLayout>
</template>
