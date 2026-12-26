<script setup lang="ts">
/**
 * Dépôt d'un fichier (Molecules/File Dropzone). Vide : zone pointillée, glisser ou « parcourir ».
 * Rempli : aperçu, nom, détails, « Remplacer » et « Supprimer ». Le composant n'envoie rien :
 * il émet `select` avec le fichier choisi, la page fait l'envoi et repasse l'aperçu.
 */
import { CircleAlert, Upload } from 'lucide-vue-next';
import { ref } from 'vue';

const props = defineProps<{
    id: string;
    label: string;
    dropText: string;
    browseLabel: string;
    replaceLabel: string;
    removeLabel: string;
    hint?: string;
    accept?: string;
    preview?: string | null;
    fileName?: string;
    fileMeta?: string;
    busy?: boolean;
    busyLabel?: string;
    error?: string;
}>();
const emit = defineEmits<{ select: [file: File]; remove: [] }>();

const input = ref<HTMLInputElement | null>(null);
const over = ref(false);

function pick(event: Event) {
    const target = event.target as HTMLInputElement;
    const file = target.files?.[0];
    target.value = '';
    if (file) emit('select', file);
}

function drop(event: DragEvent) {
    over.value = false;
    if (props.busy) return;
    const file = event.dataTransfer?.files?.[0];
    if (file) emit('select', file);
}

const describedBy = [props.hint && `${props.id}-hint`, props.error && `${props.id}-error`].filter(Boolean).join(' ');
</script>

<template>
    <div class="flex flex-col gap-2">
        <span :id="`${id}-label`" class="text-[13px] font-medium text-text-primary">{{ label }}</span>
        <input
            :id="id"
            ref="input"
            type="file"
            class="sr-only"
            :accept="accept"
            :disabled="busy"
            :aria-labelledby="`${id}-label`"
            :aria-describedby="describedBy || undefined"
            :aria-invalid="error ? true : undefined"
            @change="pick"
        />

        <div
            v-if="preview"
            class="flex w-full max-w-[420px] items-center gap-4 rounded-md border border-border p-4"
            :class="error && 'border-danger'"
        >
            <span
                class="flex size-22 shrink-0 items-center justify-center overflow-hidden rounded-control bg-surface-raised"
            >
                <img :src="preview" alt="" class="size-full object-cover" />
            </span>
            <span class="flex min-w-0 flex-1 flex-col gap-1">
                <span v-if="fileName" class="truncate text-sm font-semibold text-text-primary">{{ fileName }}</span>
                <span v-if="busy" class="text-xs text-text-muted" role="status">{{ busyLabel }}</span>
                <span v-else-if="fileMeta" class="text-xs text-text-muted">{{ fileMeta }}</span>
                <span class="flex gap-3 pt-1.5 text-[13px] font-semibold">
                    <button
                        type="button"
                        class="text-text-primary hover:underline disabled:opacity-50"
                        :disabled="busy"
                        @click="input?.click()"
                    >
                        {{ replaceLabel }}
                    </button>
                    <button
                        type="button"
                        class="text-danger hover:underline disabled:opacity-50"
                        :disabled="busy"
                        @click="emit('remove')"
                    >
                        {{ removeLabel }}
                    </button>
                </span>
            </span>
        </div>

        <label
            v-else
            :for="id"
            class="flex min-h-30 w-full max-w-[420px] cursor-pointer flex-col items-center justify-center gap-1.5 rounded-md border-[1.5px] border-dashed px-4 py-5 text-center transition-colors duration-150 focus-within:border-inverse"
            :class="[
                over ? 'border-inverse bg-surface-raised' : error ? 'border-danger' : 'border-neutral-strong',
                busy && 'cursor-wait opacity-70',
            ]"
            @dragenter.prevent="over = true"
            @dragover.prevent="over = true"
            @dragleave.prevent="over = false"
            @drop.prevent="drop"
        >
            <span class="flex size-9 items-center justify-center rounded-full bg-surface-raised text-text-primary">
                <Upload :size="16" aria-hidden="true" />
            </span>
            <span v-if="busy" class="text-[13px] font-medium text-text-primary" role="status">{{ busyLabel }}</span>
            <span v-else class="text-[13px] font-medium text-text-primary">
                {{ dropText }} <span class="font-semibold text-accent-text">{{ browseLabel }}</span>
            </span>
            <span v-if="hint" :id="`${id}-hint`" class="text-xs text-text-muted">{{ hint }}</span>
        </label>
        <p v-if="preview && hint" :id="`${id}-hint`" class="text-xs text-text-muted">{{ hint }}</p>

        <p v-if="error" :id="`${id}-error`" class="flex items-center gap-1.5 text-xs text-danger">
            <CircleAlert :size="14" aria-hidden="true" />{{ error }}
        </p>
    </div>
</template>
