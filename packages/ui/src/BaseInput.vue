<script setup lang="ts">
/**
 * Champ d'une ligne (Atoms/Text Input) : normal, focus, erreur, désactivé, lecture seule.
 * `prefix` affiche une pastille fixe devant la saisie (indicatif « +225 » de S25).
 * Un mot de passe avec `revealLabel` et `concealLabel` reçoit le bouton œil (Champ mot de passe ·
 * Afficher / masquer) : masqué par défaut et après l'envoi du formulaire ; il remplace l'icône
 * d'alerte, le message d'erreur sous le champ suffisant.
 */
import { CircleAlert, Eye, EyeOff } from 'lucide-vue-next';
import { computed, onBeforeUnmount, onMounted, ref } from 'vue';

import BaseTooltip from './BaseTooltip.vue';

import BaseField from './BaseField.vue';
import { fieldClasses, stateClasses } from './fields';

const props = defineProps<{
    id: string;
    label?: string;
    /** Nom accessible quand le champ n'a pas de libellé visible (recherche). */
    ariaLabel?: string;
    hint?: string;
    error?: string;
    type?: 'text' | 'email' | 'password' | 'search' | 'tel' | 'url' | 'number';
    name?: string;
    placeholder?: string;
    autocomplete?: string;
    required?: boolean;
    disabled?: boolean;
    readonly?: boolean;
    prefix?: string;
    /** Nom du bouton œil quand le mot de passe est masqué (« Afficher le mot de passe »). */
    revealLabel?: string;
    /** … et quand il est affiché (« Masquer le mot de passe »). */
    concealLabel?: string;
}>();

const model = defineModel<string>({ default: '' });

const revealed = ref(false);
const toggleable = computed(() => props.type === 'password' && !!props.revealLabel && !!props.concealLabel);
const inputType = computed(() => (toggleable.value && revealed.value ? 'text' : (props.type ?? 'text')));

const input = ref<HTMLInputElement | null>(null);
const conceal = () => (revealed.value = false);
onMounted(() => input.value?.form?.addEventListener('submit', conceal));
onBeforeUnmount(() => input.value?.form?.removeEventListener('submit', conceal));
</script>

<template>
    <BaseField :id="id" :label="label" :hint="hint" :error="error" :required="required">
        <template #default="{ describedBy, invalid }">
            <div class="relative">
                <span
                    v-if="prefix"
                    class="pointer-events-none absolute top-1/2 left-1.5 -translate-y-1/2 rounded-sm bg-surface px-2 py-1.5 text-[13px] leading-4 font-medium text-text-primary"
                    aria-hidden="true"
                    >{{ prefix }}</span
                >
                <input
                    :id="id"
                    ref="input"
                    v-model="model"
                    :type="inputType"
                    :name="name"
                    :placeholder="placeholder"
                    :autocomplete="autocomplete"
                    :required="required"
                    :disabled="disabled"
                    :readonly="readonly"
                    :aria-label="ariaLabel"
                    :aria-invalid="invalid || undefined"
                    :aria-describedby="describedBy"
                    :class="[
                        fieldClasses,
                        stateClasses(invalid),
                        'h-11',
                        (invalid || toggleable) && 'pr-10',
                        prefix && 'pl-[62px] text-[13px]',
                    ]"
                />
                <BaseTooltip v-if="toggleable" :label="revealed ? concealLabel! : revealLabel!">
                    <button
                        type="button"
                        :aria-label="revealed ? concealLabel : revealLabel"
                        :aria-pressed="revealed"
                        :aria-controls="id"
                        :disabled="disabled"
                        class="absolute top-1/2 right-2 flex size-7 -translate-y-1/2 items-center justify-center rounded-sm text-text-muted transition-colors duration-150 hover:text-text-primary focus-visible:text-text-primary focus-visible:outline-none"
                        @click="revealed = !revealed"
                    >
                        <EyeOff v-if="revealed" :size="16" aria-hidden="true" />
                        <Eye v-else :size="16" aria-hidden="true" />
                    </button>
                </BaseTooltip>
                <CircleAlert
                    v-else-if="invalid"
                    :size="16"
                    class="pointer-events-none absolute top-1/2 right-3 -translate-y-1/2 text-danger"
                    aria-hidden="true"
                />
            </div>
        </template>
    </BaseField>
</template>
