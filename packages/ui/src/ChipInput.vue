<script setup lang="ts">
/**
 * Plusieurs valeurs saisies en étiquettes (S25 « Emails », rôles) : Entrée, virgule, point-virgule,
 * espace ou sortie du champ valident la saisie ; un collage de plusieurs adresses les sépare ;
 * Retour arrière dans un champ vide retire la dernière. `removeLabel` nomme le bouton ✕
 * (« Retirer »), suivi de la valeur. Sans `editable`, seules les étiquettes reçues s'affichent ;
 * `choices` ajoute alors « Ajouter… » (`addLabel`) dans le champ, qui ouvre la liste à ajouter
 * (rôles de S25), sinon le slot `#input` prend la place du champ.
 * `collapseAfter` replie les étiquettes suivantes en « +N autre » (`moreLabel`) ; un clic les
 * déplie (`v-model:expanded`).
 */
import { X } from 'lucide-vue-next';
import {
    DropdownMenuContent,
    DropdownMenuItem,
    DropdownMenuPortal,
    DropdownMenuRoot,
    DropdownMenuTrigger,
} from 'reka-ui';
import { computed, ref, watch } from 'vue';

import BaseField from './BaseField.vue';
import { stateClasses } from './fields';
import type { Option } from './types';

const props = withDefaults(
    defineProps<{
        id: string;
        removeLabel: string;
        label?: string;
        hint?: string;
        error?: string;
        placeholder?: string;
        type?: 'text' | 'email';
        /** Libellé affiché d'une valeur (le nom d'un rôle pour son id). */
        display?: (value: string) => string;
        /** Une valeur à signaler en rouge (adresse mal formée, refusée par le serveur). */
        flagged?: (value: string) => boolean;
        editable?: boolean;
        choices?: Option[];
        addLabel?: string;
        collapseAfter?: number;
        moreLabel?: (count: number) => string;
    }>(),
    { type: 'text', editable: true },
);

const model = defineModel<string[]>({ default: () => [] });
const expanded = defineModel<boolean>('expanded', { default: false });
const visible = computed(() =>
    expanded.value || props.collapseAfter === undefined ? model.value : model.value.slice(0, props.collapseAfter),
);
const hidden = computed(() => model.value.length - visible.value.length);

function add(value: string) {
    if (!model.value.includes(value)) model.value = [...model.value, value];
}
const draft = ref('');
const field = ref<HTMLInputElement | null>(null);
const SEPARATORS = /[\s,;]+/;

function commit() {
    const values = draft.value
        .split(SEPARATORS)
        .map((value) => value.trim())
        .filter((value) => value !== '' && !model.value.includes(value));
    if (values.length) model.value = [...model.value, ...new Set(values)];
    draft.value = '';
}

// Un collage « a@x.ci, b@x.ci » arrive d'un coup : on le découpe aussitôt.
watch(draft, (value) => {
    if (SEPARATORS.test(value) && value.trim() !== '') commit();
});

function onKeydown(event: KeyboardEvent) {
    // L'espace aussi est traité à la frappe : laissé dans la saisie, une frappe rapide collerait
    // la lettre suivante à l'adresse avant le découpage.
    if (event.key === 'Enter' || event.key === ',' || event.key === ';' || event.key === ' ') {
        event.preventDefault();
        commit();
    } else if (event.key === 'Backspace' && draft.value === '' && model.value.length > 0) {
        model.value = model.value.slice(0, -1);
    }
}

function remove(value: string) {
    model.value = model.value.filter((item) => item !== value);
}

const shown = (value: string) => props.display?.(value) ?? value;
</script>

<template>
    <BaseField :id="id" :label="label" :hint="hint" :error="error">
        <template #default="{ describedBy, invalid }">
            <div
                class="flex min-h-11 w-full flex-wrap items-center gap-1.5 rounded-control border bg-surface-raised px-2.5 py-2 transition-colors duration-150 focus-within:border-[1.5px] focus-within:border-inverse"
                :class="stateClasses(invalid)"
                @click.self="field?.focus()"
            >
                <span
                    v-for="value in visible"
                    :key="value"
                    class="inline-flex items-center gap-1.5 rounded-pill border bg-surface py-[5px] pr-1.5 pl-3 text-[13px] leading-4 font-medium"
                    :class="flagged?.(value) ? 'border-danger text-danger' : 'border-transparent text-text-primary'"
                >
                    {{ shown(value) }}
                    <button
                        type="button"
                        class="flex size-4 items-center justify-center rounded-full text-text-muted hover:text-text-primary"
                        :aria-label="`${removeLabel} ${shown(value)}`"
                        :title="`${removeLabel} ${shown(value)}`"
                        @click="remove(value)"
                    >
                        <X :size="13" aria-hidden="true" />
                    </button>
                </span>
                <button
                    v-if="hidden > 0"
                    type="button"
                    class="inline-flex items-center rounded-pill border border-transparent bg-surface px-3 py-[5px] text-[13px] leading-4 font-medium text-text-primary hover:border-border"
                    @click="expanded = true"
                >
                    {{ moreLabel?.(hidden) ?? `+${hidden}` }}
                </button>
                <input
                    v-if="editable"
                    :id="id"
                    ref="field"
                    v-model="draft"
                    :type="type"
                    :placeholder="model.length ? '' : placeholder"
                    :aria-describedby="describedBy"
                    :aria-invalid="invalid || undefined"
                    class="h-8 min-w-2 flex-1 bg-transparent px-1 text-sm text-text-primary placeholder:text-text-muted focus:min-w-36 focus:outline-none"
                    @keydown="onKeydown"
                    @blur="commit"
                />
                <DropdownMenuRoot v-else-if="choices" :modal="false">
                    <DropdownMenuTrigger
                        v-if="choices.length"
                        :id="id"
                        :aria-describedby="describedBy"
                        class="h-8 rounded-sm px-1 text-left text-[13px] text-text-muted hover:text-text-primary focus-visible:outline-2 focus-visible:outline-inverse"
                    >
                        {{ addLabel }}
                    </DropdownMenuTrigger>
                    <DropdownMenuPortal>
                        <DropdownMenuContent
                            align="start"
                            :side-offset="6"
                            class="z-60 flex max-h-[280px] min-w-[220px] flex-col gap-0.5 overflow-y-auto rounded-md border border-border bg-surface p-1.5 shadow-[0_12px_32px_#00000055]"
                        >
                            <DropdownMenuItem
                                v-for="choice in choices"
                                :key="choice.value"
                                class="cursor-pointer rounded-[10px] px-3 py-2.5 text-sm text-text-primary outline-none data-highlighted:bg-surface-raised"
                                @select="add(choice.value)"
                            >
                                {{ choice.label }}
                            </DropdownMenuItem>
                        </DropdownMenuContent>
                    </DropdownMenuPortal>
                </DropdownMenuRoot>
                <slot v-else name="input" />
            </div>
        </template>
    </BaseField>
</template>
