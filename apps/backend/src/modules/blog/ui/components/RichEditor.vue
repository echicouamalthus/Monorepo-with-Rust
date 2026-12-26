<script setup lang="ts">
/**
 * Éditeur riche (TipTap). Il ne propose que ce que le serveur garde après nettoyage
 * (`blog::content::sanitize`) : titres, gras, italique, barré, listes, citation, code, lien, image.
 */
import Image from '@tiptap/extension-image';
import StarterKit from '@tiptap/starter-kit';
import { EditorContent, useEditor } from '@tiptap/vue-3';
import {
    Bold,
    Code,
    Heading2,
    Heading3,
    ImagePlus,
    Italic,
    Link2,
    List,
    ListOrdered,
    LoaderCircle,
    Quote,
    Strikethrough,
} from 'lucide-vue-next';
import type { Component } from 'vue';
import { computed, onBeforeUnmount, ref } from 'vue';

import { BaseButton, BaseTooltip } from '@app/ui';

import { useTranslate } from '../../../core/ui/composables/useLocale';
import { proseClass } from './prose';
import { uploadImage } from './upload-image';

const props = defineProps<{ id: string; invalid?: boolean; describedBy?: string }>();
const model = defineModel<string>({ required: true });

const { t, tr } = useTranslate();
const fileInput = ref<HTMLInputElement>();
const uploading = ref(false);
const uploadError = ref<string | null>(null);
// Adresse du lien en cours de saisie (pas de boîte de dialogue du navigateur).
const linkDraft = ref<string | null>(null);

const editor = useEditor({
    extensions: [
        StarterKit.configure({
            heading: { levels: [2, 3] },
            underline: false,
            link: { openOnClick: false, autolink: true, protocols: ['mailto'] },
        }),
        Image,
    ],
    content: model.value,
    editorProps: {
        attributes: {
            id: props.id,
            class: `min-h-64 px-4 py-3 outline-none ${proseClass}`,
            ...(props.describedBy ? { 'aria-describedby': props.describedBy } : {}),
        },
    },
    onUpdate: ({ editor }) => {
        model.value = editor.isEmpty ? '' : editor.getHTML();
    },
});

onBeforeUnmount(() => editor.value?.destroy());

type Tool = { label: string; icon: Component; active: boolean; run: () => void };

/** Les outils de la barre, avec leur état pour la sélection courante. */
const tools = computed<Tool[]>(() => {
    const e = editor.value;
    if (!e) return [];
    const chain = () => e.chain().focus();
    // statiques: autorisé — outils fixés par le nettoyage serveur (blog::content::sanitize), pas des données.
    return [
        {
            label: 'blog.editor.heading',
            icon: Heading2,
            active: e.isActive('heading', { level: 2 }),
            run: () => chain().toggleHeading({ level: 2 }).run(),
        },
        {
            label: 'blog.editor.subheading',
            icon: Heading3,
            active: e.isActive('heading', { level: 3 }),
            run: () => chain().toggleHeading({ level: 3 }).run(),
        },
        { label: 'blog.editor.bold', icon: Bold, active: e.isActive('bold'), run: () => chain().toggleBold().run() },
        {
            label: 'blog.editor.italic',
            icon: Italic,
            active: e.isActive('italic'),
            run: () => chain().toggleItalic().run(),
        },
        {
            label: 'blog.editor.strike',
            icon: Strikethrough,
            active: e.isActive('strike'),
            run: () => chain().toggleStrike().run(),
        },
        {
            label: 'blog.editor.bullet_list',
            icon: List,
            active: e.isActive('bulletList'),
            run: () => chain().toggleBulletList().run(),
        },
        {
            label: 'blog.editor.ordered_list',
            icon: ListOrdered,
            active: e.isActive('orderedList'),
            run: () => chain().toggleOrderedList().run(),
        },
        {
            label: 'blog.editor.quote',
            icon: Quote,
            active: e.isActive('blockquote'),
            run: () => chain().toggleBlockquote().run(),
        },
        {
            label: 'blog.editor.code',
            icon: Code,
            active: e.isActive('codeBlock'),
            run: () => chain().toggleCodeBlock().run(),
        },
        { label: 'blog.editor.link', icon: Link2, active: e.isActive('link'), run: toggleLink },
    ];
});

function toggleLink() {
    if (editor.value?.isActive('link')) {
        editor.value.chain().focus().unsetLink().run();
    } else {
        linkDraft.value = 'https://';
    }
}

function applyLink() {
    if (linkDraft.value && linkDraft.value !== 'https://') {
        editor.value?.chain().focus().extendMarkRange('link').setLink({ href: linkDraft.value }).run();
    }
    linkDraft.value = null;
}

async function insertImage(event: Event) {
    const input = event.target as HTMLInputElement;
    const file = input.files?.[0];
    input.value = '';
    if (!file) return;
    uploading.value = true;
    uploadError.value = null;
    try {
        const image = await uploadImage(file);
        editor.value?.chain().focus().setImage({ src: image.url, alt: file.name }).run();
    } catch (error) {
        uploadError.value = (error as Error).message;
    } finally {
        uploading.value = false;
    }
}

function toolClass(active: boolean): string {
    return active ? 'bg-inverse text-on-inverse' : 'text-text-muted hover:bg-surface-raised hover:text-text-primary';
}
</script>

<template>
    <div class="overflow-hidden rounded-control border bg-surface" :class="invalid ? 'border-danger' : 'border-border'">
        <div
            role="toolbar"
            :aria-label="t('blog.editor.toolbar')"
            class="flex flex-wrap items-center gap-1 border-b border-border px-2 py-1.5"
        >
            <BaseTooltip v-for="tool in tools" :key="tool.label" :label="t(tool.label)">
                <button
                    type="button"
                    :aria-label="t(tool.label)"
                    :aria-pressed="tool.active"
                    class="flex size-8 items-center justify-center rounded-sm transition-colors duration-150"
                    :class="toolClass(tool.active)"
                    @click="tool.run"
                >
                    <component :is="tool.icon" :size="16" aria-hidden="true" />
                </button>
            </BaseTooltip>
            <BaseTooltip :label="t(uploading ? 'blog.image.uploading' : 'blog.editor.image')">
                <button
                    type="button"
                    :aria-label="t(uploading ? 'blog.image.uploading' : 'blog.editor.image')"
                    :disabled="uploading"
                    class="flex size-8 items-center justify-center rounded-sm transition-colors duration-150"
                    :class="toolClass(false)"
                    @click="fileInput?.click()"
                >
                    <LoaderCircle v-if="uploading" :size="16" class="animate-spin" aria-hidden="true" />
                    <ImagePlus v-else :size="16" aria-hidden="true" />
                </button>
            </BaseTooltip>
            <input
                ref="fileInput"
                type="file"
                accept="image/png,image/jpeg,image/gif,image/webp"
                class="hidden"
                @change="insertImage"
            />
        </div>
        <div v-if="linkDraft !== null" class="flex items-center gap-2 border-b border-border px-2 py-1.5">
            <input
                v-model="linkDraft"
                autofocus
                :aria-label="t('blog.editor.link_url')"
                class="h-8 flex-1 rounded-sm border border-border bg-surface px-2 text-sm text-text-primary focus:border-text-primary focus:outline-none"
                @keydown.enter.prevent="applyLink"
            />
            <BaseButton size="sm" @click="applyLink">{{ t('blog.editor.link_add') }}</BaseButton>
            <BaseButton size="sm" variant="secondary" @click="linkDraft = null">{{
                t('core.common.cancel')
            }}</BaseButton>
        </div>
        <EditorContent :editor="editor" />
        <p v-if="uploadError" class="border-t border-border px-4 py-2 text-xs text-danger">{{ tr(uploadError) }}</p>
    </div>
</template>
