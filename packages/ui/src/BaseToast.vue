<script setup lang="ts">
/** Message de retour (Molecules/Toast) : icône de statut, titre, détail, bouton fermer nommé par `closeLabel`. */
import { CircleAlert, CircleCheck, X } from 'lucide-vue-next';

withDefaults(
    defineProps<{
        title: string;
        description?: string;
        /** Lien à la fin de la description (« Télécharger le rapport »). */
        actionLabel?: string;
        closeLabel: string;
        variant?: 'success' | 'danger';
    }>(),
    { variant: 'success' },
);
const emit = defineEmits<{ close: []; action: [] }>();
</script>

<template>
    <div
        :role="variant === 'danger' ? 'alert' : 'status'"
        class="flex w-[360px] max-w-full items-start gap-3 rounded-md border border-border bg-surface-raised p-4 shadow-[0_16px_40px_#00000066]"
    >
        <CircleCheck v-if="variant === 'success'" :size="20" class="shrink-0 text-success" aria-hidden="true" />
        <CircleAlert v-else :size="20" class="shrink-0 text-danger" aria-hidden="true" />
        <div class="flex min-w-0 flex-1 flex-col gap-[3px]">
            <p class="text-sm font-semibold text-text-primary">{{ title }}</p>
            <p v-if="description || actionLabel" class="text-xs leading-normal text-text-muted">
                {{ description }}
                <button
                    v-if="actionLabel"
                    type="button"
                    class="underline-offset-2 hover:text-text-primary hover:underline"
                    @click="emit('action')"
                >
                    {{ actionLabel }}
                </button>
            </p>
        </div>
        <button
            type="button"
            :aria-label="closeLabel"
            class="shrink-0 rounded-full text-text-muted transition-colors duration-150 hover:text-text-primary"
            @click="emit('close')"
        >
            <X :size="16" />
        </button>
    </div>
</template>
