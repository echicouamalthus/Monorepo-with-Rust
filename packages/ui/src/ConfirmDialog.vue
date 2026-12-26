<script setup lang="ts">
/**
 * Confirmation d'une action risquée (M43, Organisms/Confirm Dialog) : pastille danger, titre,
 * explication, saisie facultative du mot attendu ou champ du slot (motif de M29 « Désactiver »),
 * Annuler + bouton danger. Échap ou Annuler ferment.
 */
import { CircleAlert } from 'lucide-vue-next';
import {
    AlertDialogAction,
    AlertDialogCancel,
    AlertDialogContent,
    AlertDialogDescription,
    AlertDialogOverlay,
    AlertDialogPortal,
    AlertDialogRoot,
    AlertDialogTitle,
} from 'reka-ui';
import { computed, ref, watch } from 'vue';

import BaseIcon from './BaseIcon.vue';

const props = withDefaults(
    defineProps<{
        title: string;
        description?: string;
        confirmLabel: string;
        cancelLabel: string;
        /** Le mot à recopier avant de confirmer, et la consigne qui l'annonce. */
        expected?: string;
        expectedLabel?: string;
        processing?: boolean;
        /** Icône du bouton de confirmation (registre `icons.ts`). */
        confirmIcon?: string;
        /** Icône de la pastille danger (registre `icons.ts`). */
        badgeIcon?: string;
        /** Désactive la confirmation tant qu'un champ du slot n'est pas rempli. */
        disabled?: boolean;
        /** `neutral` : pastille grise pour une action sans perte de données (Se déconnecter ?). */
        badgeTone?: 'danger' | 'neutral';
    }>(),
    { confirmIcon: 'trash-2', badgeIcon: 'triangle-alert', badgeTone: 'danger' },
);
const open = defineModel<boolean>('open', { default: false });
const emit = defineEmits<{ confirm: [] }>();

const typed = ref('');
watch(open, () => (typed.value = ''));
const ready = computed(
    () => !props.processing && !props.disabled && (!props.expected || typed.value === props.expected),
);
</script>

<template>
    <AlertDialogRoot v-model:open="open">
        <AlertDialogPortal>
            <AlertDialogOverlay class="fixed inset-0 z-40 bg-black/60" />
            <AlertDialogContent
                class="fixed top-1/2 left-1/2 z-50 flex w-[calc(100%-2rem)] max-w-[460px] -translate-x-1/2 -translate-y-1/2 flex-col gap-5 rounded-card border border-border bg-surface p-7 font-sans text-text-primary shadow-[0_24px_64px_#00000080] focus:outline-none"
            >
                <span
                    class="flex size-12 items-center justify-center rounded-[14px]"
                    :class="badgeTone === 'neutral' ? 'bg-surface-raised text-text-primary' : 'bg-danger-soft text-danger'"
                >
                    <BaseIcon :name="badgeIcon" :size="22" />
                </span>
                <div class="flex flex-col gap-2">
                    <AlertDialogTitle class="text-xl font-semibold">{{ title }}</AlertDialogTitle>
                    <AlertDialogDescription v-if="description" class="text-[13px] leading-normal text-text-muted">
                        {{ description }}
                    </AlertDialogDescription>
                </div>
                <label v-if="expected" class="flex flex-col gap-2 text-[13px] text-text-muted">
                    <span class="flex items-center gap-1.5"
                        ><CircleAlert :size="14" aria-hidden="true" />{{ expectedLabel }}</span
                    >
                    <input
                        v-model="typed"
                        type="text"
                        autocomplete="off"
                        class="h-11 w-full rounded-control border border-border bg-surface-raised px-3.5 text-sm text-text-primary focus:border-[1.5px] focus:border-inverse focus:outline-none"
                    />
                </label>
                <slot />
                <div class="flex justify-end gap-2.5">
                    <AlertDialogCancel
                        class="inline-flex h-11 items-center rounded-pill border border-border px-5 text-sm font-semibold transition-colors duration-150 hover:bg-surface-raised"
                    >
                        {{ cancelLabel }}
                    </AlertDialogCancel>
                    <AlertDialogAction
                        :disabled="!ready"
                        class="inline-flex h-11 items-center gap-2 rounded-pill bg-danger px-5 text-sm font-semibold text-on-inverse transition duration-150 hover:brightness-110 disabled:cursor-not-allowed disabled:opacity-50"
                        @click.prevent="emit('confirm')"
                    >
                        <BaseIcon :name="confirmIcon" :size="16" />{{ confirmLabel }}
                    </AlertDialogAction>
                </div>
            </AlertDialogContent>
        </AlertDialogPortal>
    </AlertDialogRoot>
</template>
