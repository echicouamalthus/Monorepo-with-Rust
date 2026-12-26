<script setup lang="ts">
/** Formulaire d'un article : texte, couverture, contenu riche, auteur, catégorie, tags. */
import { useForm } from '@inertiajs/vue3';
import { computed, ref } from 'vue';

import type { FormState, PostFormOptions, StorePost } from '@contracts';
import { BaseButton, BaseCheckbox, BaseField, BaseInput, BaseSelect, BaseTextarea, FileDropzone } from '@app/ui';

import { useTranslate } from '../../../core/ui/composables/useLocale';
import { choiceOptions, idModel } from '../../../core/ui/composables/choices';
import RichEditor from './RichEditor.vue';
import { uploadImage } from './upload-image';

const props = withDefaults(
    defineProps<{
        initial: FormState<StorePost>;
        coverUrl?: string | null;
        options: PostFormOptions;
        canChooseAuthor: boolean;
        action: string;
        method: 'post' | 'put';
        submitLabel: string;
    }>(),
    { coverUrl: null },
);

const { t, tr } = useTranslate();
const form = useForm<FormState<StorePost>>(props.initial);
const cover = ref(props.coverUrl);
const coverError = ref<string | null>(null);
const uploading = ref(false);

const authorOptions = computed(() =>
    choiceOptions(
        t('blog.post.own_author'),
        props.options.authors.map((author) => ({ id: author.id, label: author.name })),
    ),
);
const categoryOptions = computed(() =>
    choiceOptions(
        t('blog.post.no_category'),
        props.options.categories.map((category) => ({ id: category.id, label: category.name })),
    ),
);
const authorId = idModel(
    () => form.author_id,
    (id) => (form.author_id = id),
);
const categoryId = idModel(
    () => form.category_id,
    (id) => (form.category_id = id),
);

function setTag(id: number, checked: boolean | 'indeterminate') {
    form.tag_ids = checked === true ? [...form.tag_ids, id] : form.tag_ids.filter((tag) => tag !== id);
}

const coverName = ref(props.coverUrl ? decodeURIComponent(props.coverUrl.split('/').pop() ?? '') : undefined);
const coverMeta = ref<string | undefined>(undefined);

async function changeCover(file: File) {
    uploading.value = true;
    coverError.value = null;
    try {
        const image = await uploadImage(file);
        form.cover_path = image.path;
        cover.value = image.url;
        coverName.value = file.name;
        coverMeta.value = t('blog.image.meta', {
            type: (file.name.split('.').pop() ?? '').toUpperCase(),
            size: Math.max(1, Math.round(file.size / 1024)),
        });
    } catch (error) {
        coverError.value = (error as Error).message;
    } finally {
        uploading.value = false;
    }
}

function removeCover() {
    form.cover_path = null;
    cover.value = null;
    coverName.value = undefined;
    coverMeta.value = undefined;
}

function submit() {
    form.submit(props.method, props.action);
}
</script>

<template>
    <form class="flex max-w-3xl flex-col gap-5 rounded-card bg-surface p-6" @submit.prevent="submit">
        <BaseInput id="title" v-model="form.title" :label="t('blog.post.title')" :error="tr(form.errors.title)" />
        <BaseTextarea
            id="summary"
            :model-value="form.summary ?? ''"
            :rows="2"
            :label="t('blog.post.summary')"
            :hint="t('blog.post.summary_hint')"
            :error="tr(form.errors.summary)"
            @update:model-value="form.summary = $event"
        />

        <FileDropzone
            id="cover"
            :label="t('blog.post.cover')"
            :drop-text="t('blog.post.cover_drop')"
            :browse-label="t('blog.post.cover_browse')"
            :replace-label="t('blog.post.cover_change')"
            :remove-label="t('blog.post.cover_remove')"
            :hint="t('blog.post.cover_hint')"
            accept="image/png,image/jpeg,image/gif,image/webp"
            :preview="cover"
            :file-name="coverName"
            :file-meta="coverMeta"
            :busy="uploading"
            :busy-label="t('blog.image.uploading')"
            :error="tr(coverError ?? form.errors.cover_path) || undefined"
            @select="changeCover"
            @remove="removeCover"
        />

        <BaseField id="content" :label="t('blog.post.content')" :error="tr(form.errors.content)">
            <template #default="{ describedBy, invalid }">
                <RichEditor id="content" v-model="form.content" :invalid="invalid" :described-by="describedBy" />
            </template>
        </BaseField>

        <div class="grid grid-cols-2 gap-4">
            <BaseSelect
                v-if="canChooseAuthor"
                id="author"
                v-model="authorId"
                :options="authorOptions"
                :label="t('blog.post.author')"
                :error="tr(form.errors.author_id)"
            />
            <BaseSelect
                id="category"
                v-model="categoryId"
                :options="categoryOptions"
                :label="t('blog.post.category')"
                :error="tr(form.errors.category_id)"
            />
        </div>
        <p v-if="!canChooseAuthor && form.errors.author_id" class="text-xs text-danger">
            {{ tr(form.errors.author_id) }}
        </p>

        <fieldset v-if="options.tags.length > 0" class="flex flex-col gap-2">
            <legend class="mb-1 text-[13px] font-medium">{{ t('blog.post.tags') }}</legend>
            <div class="flex flex-wrap gap-4">
                <BaseCheckbox
                    v-for="tag in options.tags"
                    :id="`tag-${tag.id}`"
                    :key="tag.id"
                    :model-value="form.tag_ids.includes(tag.id)"
                    :label="tag.name"
                    @update:model-value="setTag(tag.id, $event)"
                />
            </div>
            <p v-if="form.errors.tag_ids" class="text-xs text-danger">{{ tr(form.errors.tag_ids) }}</p>
        </fieldset>

        <div class="flex gap-2">
            <BaseButton type="submit" :loading="form.processing" :disabled="uploading">{{ submitLabel }}</BaseButton>
            <BaseButton href="/admin/blog/posts" variant="secondary">{{ t('core.common.cancel') }}</BaseButton>
        </div>
    </form>
</template>
