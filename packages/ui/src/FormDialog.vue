<script setup lang="ts">
/**
 * Fenêtre à formulaire (Organisms/Modal, M21 et M24) : titre, explication, bouton fermer nommé
 * par `closeLabel`, champs dans le slot, actions dans `#footer`. Échap ou le bouton ferment.
 * `width` suit la maquette de chaque fenêtre (520 par défaut) ; `plain` retire les séparateurs
 * et grandit le titre (S25 « Inviter des utilisateurs »).
 */
import { X } from 'lucide-vue-next';
import {
    DialogClose,
    DialogContent,
    DialogDescription,
    DialogOverlay,
    DialogPortal,
    DialogRoot,
    DialogTitle,
} from 'reka-ui';

withDefaults(
    defineProps<{ title: string; description?: string; closeLabel: string; width?: number; plain?: boolean }>(),
    {
        width: 520,
    },
);
const open = defineModel<boolean>('open', { default: false });
const emit = defineEmits<{ submit: [] }>();
</script>

<template>
    <DialogRoot v-model:open="open">
        <DialogPortal>
            <DialogOverlay class="fixed inset-0 z-40 bg-black/60" />
            <DialogContent
                class="fixed top-1/2 left-1/2 z-50 flex max-h-[calc(100%-2rem)] w-[calc(100%-2rem)] -translate-x-1/2 -translate-y-1/2 flex-col overflow-y-auto rounded-card border border-border bg-surface p-7 font-sans text-text-primary shadow-[0_24px_64px_#00000080] focus:outline-none"
                :style="{ maxWidth: `${width}px` }"
            >
                <form class="flex flex-col gap-5" @submit.prevent="emit('submit')">
                    <div
                        class="flex items-start justify-between gap-4"
                        :class="plain ? '' : 'border-b border-border pb-5'"
                    >
                        <div class="flex flex-col" :class="plain ? 'gap-1' : 'gap-2'">
                            <DialogTitle class="font-semibold" :class="plain ? 'text-[22px]' : 'text-xl'">{{
                                title
                            }}</DialogTitle>
                            <DialogDescription v-if="description" class="text-[13px] leading-normal text-text-muted">
                                {{ description }}
                            </DialogDescription>
                        </div>
                        <DialogClose
                            :aria-label="closeLabel"
                            :title="closeLabel"
                            class="flex size-10 shrink-0 items-center justify-center rounded-full bg-surface-raised text-text-primary transition-colors duration-150 hover:bg-border"
                        >
                            <X :size="18" aria-hidden="true" />
                        </DialogClose>
                    </div>
                    <slot />
                    <div
                        v-if="$slots.footer"
                        class="flex items-center justify-end gap-2.5"
                        :class="plain ? 'pt-2' : 'border-t border-border pt-5'"
                    >
                        <slot name="footer" />
                    </div>
                </form>
            </DialogContent>
        </DialogPortal>
    </DialogRoot>
</template>
