<script setup lang="ts">
/**
 * Liste déroulante (Atoms/Select) : les options arrivent en prop, depuis le serveur (D-105).
 * Clavier complet par Reka UI : flèches, saisie de la première lettre, Échap. Une option peut
 * porter une icône et un ton (`accent`) : le champ les reprend quand elle est choisie (Scope Select),
 * et une pastille (`badge`) dans la liste.
 */
import { Check, ChevronDown } from 'lucide-vue-next';
import {
    SelectContent,
    SelectIcon,
    SelectItem,
    SelectItemIndicator,
    SelectItemText,
    SelectPortal,
    SelectRoot,
    SelectTrigger,
    SelectValue,
    SelectViewport,
} from 'reka-ui';

import { computed } from 'vue';

import BaseField from './BaseField.vue';
import BaseIcon from './BaseIcon.vue';
import { fieldClasses, stateClasses } from './fields';
import type { Option } from './types';

const props = defineProps<{
    id: string;
    options: Option[];
    label?: string;
    /** Nom accessible quand la liste n'a pas de libellé visible (filtre). */
    ariaLabel?: string;
    hint?: string;
    error?: string;
    name?: string;
    placeholder?: string;
    required?: boolean;
    disabled?: boolean;
}>();

const model = defineModel<string>();

// Reka garde le texte de l'option choisie tel qu'il était au montage : le libellé suit ici les
// props, donc la langue courante.
const selected = computed(() => props.options.find((option) => option.value === model.value));
</script>

<template>
    <BaseField :id="id" :label="label" :hint="hint" :error="error">
        <template #default="{ describedBy, invalid }">
            <SelectRoot v-model="model" :name="name" :required="required" :disabled="disabled">
                <SelectTrigger
                    :id="id"
                    :aria-label="ariaLabel"
                    :aria-invalid="invalid || undefined"
                    :aria-describedby="describedBy"
                    :class="[
                        fieldClasses,
                        stateClasses(invalid),
                        'group flex h-11 items-center justify-between gap-2 text-left data-[state=open]:border-text-primary data-placeholder:text-text-muted',
                        selected?.tone === 'accent' ? 'bg-accent-soft!' : '',
                    ]"
                >
                    <span class="flex min-w-0 items-center gap-2">
                        <BaseIcon
                            v-if="selected?.icon"
                            :name="selected.icon"
                            :size="16"
                            class="shrink-0"
                            :class="selected.tone === 'accent' ? 'text-accent-text' : ''"
                        />
                        <SelectValue :placeholder="placeholder" class="truncate">
                            {{ selected?.label ?? placeholder }}
                        </SelectValue>
                    </span>
                    <SelectIcon as-child>
                        <ChevronDown
                            :size="16"
                            class="shrink-0 text-text-muted transition-transform duration-150 group-data-[state=open]:rotate-180"
                            aria-hidden="true"
                        />
                    </SelectIcon>
                </SelectTrigger>
                <SelectPortal>
                    <SelectContent
                        position="popper"
                        :side-offset="6"
                        class="z-60 max-h-72 min-w-(--reka-select-trigger-width) overflow-hidden rounded-md border border-border bg-surface-raised p-1 shadow-lg"
                    >
                        <SelectViewport>
                            <SelectItem
                                v-for="option in options"
                                :key="option.value"
                                :value="option.value"
                                :disabled="option.disabled"
                                class="flex cursor-default items-center justify-between gap-3 rounded-sm px-3 py-2 text-sm text-text-primary outline-none select-none data-disabled:opacity-50 data-highlighted:bg-surface"
                            >
                                <span class="flex items-center gap-2">
                                    <BaseIcon
                                        v-if="option.icon"
                                        :name="option.icon"
                                        :size="16"
                                        class="shrink-0"
                                        :class="option.tone === 'accent' ? 'text-accent-text' : 'text-text-muted'"
                                    />
                                    <SelectItemText>{{ option.label }}</SelectItemText>
                                </span>
                                <span
                                    v-if="option.badge"
                                    class="rounded-full bg-surface px-2 py-0.5 text-[11px] font-semibold text-text-muted"
                                >
                                    {{ option.badge }}
                                </span>
                                <SelectItemIndicator>
                                    <Check :size="14" class="text-accent-text" aria-hidden="true" />
                                </SelectItemIndicator>
                            </SelectItem>
                        </SelectViewport>
                    </SelectContent>
                </SelectPortal>
            </SelectRoot>
        </template>
    </BaseField>
</template>
