<script setup lang="ts">
/**
 * Photo de profil (S21, maquette « Fiche · Photo de profil ») : glisser une image ou en choisir
 * une, aperçu rond, « Enregistrer la photo » grisé tant qu'aucune image n'est choisie ; « Retirer
 * la photo » quand il y en a une. Format et poids sont vérifiés ici pour répondre tout de suite,
 * puis par le serveur sur le contenu.
 */
import { router, useForm } from '@inertiajs/vue3';
import { computed, onBeforeUnmount, ref, watch } from 'vue';

import type { UserFile } from '@contracts';
import { BaseAvatar, BaseButton, BaseIcon, FormDialog } from '@app/ui';

import { useTranslate } from '../../../core/ui/composables/useLocale';

const props = defineProps<{ file: UserFile }>();
const open = defineModel<boolean>('open', { default: false });

const MAX_BYTES = 2 * 1024 * 1024;
const TYPES = ['image/jpeg', 'image/png', 'image/webp'];

const { t, tr } = useTranslate();
const form = useForm<{ photo: File | null }>({ photo: null });
const input = ref<HTMLInputElement | null>(null);
const preview = ref<string | null>(null);
const localError = ref<string | null>(null);
const dragging = ref(false);
const removing = ref(false);

function clear() {
    if (preview.value) URL.revokeObjectURL(preview.value);
    preview.value = null;
}

watch(open, (value) => {
    if (!value) return;
    form.reset();
    form.clearErrors();
    localError.value = null;
    clear();
});
onBeforeUnmount(clear);

function choose(file: File | undefined) {
    if (!file) return;
    localError.value = null;
    form.clearErrors();
    if (!TYPES.includes(file.type)) {
        localError.value = t('users.avatar.bad_format');
        return;
    }
    if (file.size > MAX_BYTES) {
        localError.value = t('users.avatar.too_heavy', { max: 2 });
        return;
    }
    clear();
    form.photo = file;
    preview.value = URL.createObjectURL(file);
}

function picked(event: Event) {
    const target = event.target as HTMLInputElement;
    choose(target.files?.[0]);
    target.value = '';
}

function dropped(event: DragEvent) {
    dragging.value = false;
    choose(event.dataTransfer?.files[0]);
}

const error = computed(() => localError.value ?? tr(form.errors.photo));

function submit() {
    if (!form.photo || form.processing) return;
    form.post(`${props.file.base_url}/avatar`, {
        forceFormData: true,
        preserveScroll: true,
        onSuccess: () => (open.value = false),
    });
}

function remove() {
    removing.value = true;
    router.delete(`${props.file.base_url}/avatar`, {
        preserveScroll: true,
        onSuccess: () => (open.value = false),
        onFinish: () => (removing.value = false),
    });
}
</script>

<template>
    <FormDialog
        v-model:open="open"
        :title="t('users.avatar.title', { name: file.first_name })"
        :description="t('users.avatar.description')"
        :close-label="t('core.common.close')"
        @submit="submit"
    >
        <div class="flex items-center gap-5">
            <span class="flex flex-col items-center gap-2">
                <BaseAvatar :name="file.name" :src="preview ?? file.avatar_url" size="xl" />
                <span class="text-xs text-text-muted">{{ t('users.avatar.preview') }}</span>
            </span>
            <div
                class="flex min-w-0 flex-1 flex-col items-center gap-2 rounded-xl border border-dashed px-4 py-5.5 text-center transition-colors"
                :class="
                    dragging
                        ? 'border-accent bg-accent-soft'
                        : error
                          ? 'border-danger bg-surface-raised'
                          : 'border-border bg-surface-raised'
                "
                @dragover.prevent="dragging = true"
                @dragleave="dragging = false"
                @drop.prevent="dropped"
            >
                <span class="flex size-10 items-center justify-center rounded-full bg-accent-soft text-accent-text">
                    <BaseIcon name="image-up" :size="18" />
                </span>
                <p class="text-[13px] font-medium">
                    {{ t('users.avatar.drop') }}
                    <button
                        type="button"
                        class="font-semibold text-accent-text hover:underline"
                        @click="input?.click()"
                    >
                        {{ t('users.avatar.choose') }}
                    </button>
                </p>
                <p class="text-xs text-text-muted">{{ form.photo?.name ?? t('users.avatar.formats') }}</p>
                <input
                    ref="input"
                    type="file"
                    accept="image/jpeg,image/png,image/webp"
                    class="hidden"
                    :aria-label="t('users.avatar.choose')"
                    @change="picked"
                />
            </div>
        </div>
        <p v-if="error" role="alert" class="text-xs text-danger">{{ error }}</p>
        <p class="flex gap-2.5 rounded-xl bg-surface-raised px-3.5 py-3 text-[13px] leading-normal text-text-muted">
            <BaseIcon name="info" :size="16" class="mt-0.5 shrink-0" />
            {{ t('users.avatar.info') }}
        </p>
        <template #footer>
            <BaseButton
                v-if="file.avatar_url"
                variant="ghost"
                icon="trash-2"
                class="mr-auto text-danger"
                :loading="removing"
                @click="remove"
            >
                {{ t('users.avatar.remove') }}
            </BaseButton>
            <BaseButton variant="ghost" @click="open = false">{{ t('core.common.cancel') }}</BaseButton>
            <BaseButton type="submit" icon="check" :disabled="!form.photo" :loading="form.processing">
                {{ t('users.avatar.submit') }}
            </BaseButton>
        </template>
    </FormDialog>
</template>
