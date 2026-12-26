<script setup lang="ts">
/** Formulaire d'un auteur : nom affiché, biographie, compte relié (ou auteur invité). */
import { useForm } from '@inertiajs/vue3';
import { computed } from 'vue';

import type { FormState, LinkedAccount, StoreAuthor } from '@contracts';
import { BaseButton, BaseInput, BaseSelect, BaseTextarea } from '@app/ui';

import { useTranslate } from '../../../core/ui/composables/useLocale';
import { choiceOptions, idModel } from '../../../core/ui/composables/choices';

const props = defineProps<{
    initial: FormState<StoreAuthor>;
    users: LinkedAccount[];
    action: string;
    method: 'post' | 'put';
    submitLabel: string;
}>();

const { t, tr } = useTranslate();
const form = useForm<FormState<StoreAuthor>>(props.initial);

const userOptions = computed(() =>
    choiceOptions(
        t('blog.author.no_user'),
        props.users.map((user) => ({ id: user.id, label: `${user.name} (${user.email})` })),
    ),
);
const userId = idModel(
    () => form.user_id,
    (id) => (form.user_id = id),
);

function submit() {
    form.submit(props.method, props.action);
}
</script>

<template>
    <form class="flex max-w-2xl flex-col gap-5 rounded-card bg-surface p-6" @submit.prevent="submit">
        <BaseInput id="name" v-model="form.name" :label="t('blog.author.name')" :error="tr(form.errors.name)" />
        <BaseTextarea
            id="bio"
            :model-value="form.bio ?? ''"
            :label="t('blog.author.bio')"
            :error="tr(form.errors.bio)"
            @update:model-value="form.bio = $event"
        />
        <BaseSelect
            id="user"
            v-model="userId"
            :options="userOptions"
            :label="t('blog.author.user')"
            :hint="t('blog.author.user_hint')"
            :error="tr(form.errors.user_id)"
        />
        <div class="flex gap-2">
            <BaseButton type="submit" :loading="form.processing">{{ submitLabel }}</BaseButton>
            <BaseButton href="/admin/blog/authors" variant="secondary">{{ t('core.common.cancel') }}</BaseButton>
        </div>
    </form>
</template>
