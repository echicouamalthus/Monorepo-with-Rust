<script setup lang="ts">
/**
 * Cadre commun des champs : libellé relié au contrôle, aide, message d'erreur sous le champ
 * (04 §5.2), astérisque rouge des champs obligatoires. Le contrôle reçoit par le slot les attributs d'accessibilité à poser.
 */
import { computed } from 'vue';

const props = defineProps<{ id: string; label?: string; hint?: string; error?: string; required?: boolean }>();

const describedBy = computed(
    () => [props.error && `${props.id}-error`, props.hint && `${props.id}-hint`].filter(Boolean).join(' ') || undefined,
);
</script>

<template>
    <div class="flex flex-col gap-1.5">
        <label v-if="label" :for="id" class="text-[13px] font-medium text-text-primary"
            >{{ label }}<span v-if="required" class="ml-0.5 text-danger" aria-hidden="true">*</span></label
        >
        <slot :described-by="describedBy" :invalid="Boolean(error)" />
        <p v-if="hint && !error" :id="`${id}-hint`" class="text-xs text-text-muted">{{ hint }}</p>
        <p v-if="error" :id="`${id}-error`" class="text-xs text-danger">{{ error }}</p>
    </div>
</template>
