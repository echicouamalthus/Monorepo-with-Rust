<script setup lang="ts">
/** Texte long (Atoms/Textarea) : description, adresse, modèle de message. */
import BaseField from './BaseField.vue';
import { fieldClasses, stateClasses } from './fields';

withDefaults(
    defineProps<{
        id: string;
        label?: string;
        hint?: string;
        error?: string;
        name?: string;
        placeholder?: string;
        rows?: number;
        required?: boolean;
        disabled?: boolean;
        readonly?: boolean;
    }>(),
    { rows: 4 },
);

const model = defineModel<string>({ default: '' });
</script>

<template>
    <BaseField :id="id" :label="label" :hint="hint" :error="error">
        <template #default="{ describedBy, invalid }">
            <textarea
                :id="id"
                v-model="model"
                :name="name"
                :placeholder="placeholder"
                :rows="rows"
                :required="required"
                :disabled="disabled"
                :readonly="readonly"
                :aria-invalid="invalid || undefined"
                :aria-describedby="describedBy"
                :class="[fieldClasses, stateClasses(invalid), 'min-h-26 resize-y py-3']"
            />
        </template>
    </BaseField>
</template>
