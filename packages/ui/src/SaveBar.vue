<script setup lang="ts">
/**
 * Barre d'enregistrement (Molecules/Save Bar) : elle apparaît en bas de l'écran dès la première
 * modification d'un formulaire en ligne. « Annuler » rend les valeurs d'origine.
 */
import BaseButton from './BaseButton.vue';

defineProps<{
    visible: boolean;
    message: string;
    saveLabel: string;
    cancelLabel: string;
    processing?: boolean;
}>();
const emit = defineEmits<{ save: []; cancel: [] }>();
</script>

<template>
    <Transition
        enter-active-class="transition duration-200 ease-out"
        enter-from-class="translate-y-4 opacity-0"
        leave-active-class="transition duration-150 ease-in"
        leave-to-class="translate-y-4 opacity-0"
    >
        <div
            v-if="visible"
            role="region"
            :aria-label="message"
            class="fixed bottom-6 left-1/2 z-30 flex w-[calc(100%-2rem)] max-w-[640px] -translate-x-1/2 items-center justify-between gap-4 rounded-card border border-border bg-surface-raised px-5 py-3 shadow-[0_16px_40px_#00000066]"
        >
            <p class="text-sm text-text-primary">{{ message }}</p>
            <div class="flex gap-2">
                <BaseButton variant="ghost" size="sm" :disabled="processing" @click="emit('cancel')">{{
                    cancelLabel
                }}</BaseButton>
                <BaseButton size="sm" icon="check" :loading="processing" @click="emit('save')">{{
                    saveLabel
                }}</BaseButton>
            </div>
        </div>
    </Transition>
</template>
