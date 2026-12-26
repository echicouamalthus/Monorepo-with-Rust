<script setup lang="ts">
/** `GET /blog/{slug}` : un article publié. */
import { Link } from '@inertiajs/vue3';

import type { PropsOf } from '@contracts';
import { BaseBadge } from '@app/ui';

import { useTranslate } from '../../../../core/ui/composables/useLocale';
import ShellLayout from '../../../../core/ui/layouts/ShellLayout.vue';
import { proseClass } from '../../components/prose';
import { useFormatDate } from '../../format';

defineProps<PropsOf<'blog/articles/show'>>();

const { t } = useTranslate();
const formatDate = useFormatDate();
</script>

<template>
    <ShellLayout :title="post.title" :crumbs="[{ label: post.title }]">
        <template #actions>
            <Link href="/blog" class="text-sm text-text-muted hover:text-text-primary">
                ← {{ t('blog.article.back') }}
            </Link>
        </template>

        <article class="max-w-3xl">
            <p class="text-sm text-text-muted">
                <template v-if="post.category">{{ post.category }} · </template>
                {{ formatDate(post.published_at) }} · {{ post.author.name }}
            </p>
            <p v-if="post.summary" class="mt-2 text-lg text-text-muted">{{ post.summary }}</p>
            <img v-if="post.cover_url" :src="post.cover_url" alt="" class="mt-6 w-full rounded-card" />
            <!-- Le HTML a été nettoyé côté serveur (`blog::content::sanitize`) avant l'enregistrement. -->
            <!-- eslint-disable-next-line vue/no-v-html -->
            <div class="mt-6" :class="proseClass" v-html="post.content" />
            <p v-if="post.tags.length > 0" class="mt-8 flex flex-wrap gap-2">
                <BaseBadge v-for="tag in post.tags" :key="tag">{{ tag }}</BaseBadge>
            </p>
            <aside v-if="post.author.bio" class="mt-8 rounded-card bg-surface p-5 text-sm">
                <p class="font-medium">{{ post.author.name }}</p>
                <p class="mt-1 text-text-muted">{{ post.author.bio }}</p>
            </aside>
        </article>
    </ShellLayout>
</template>
