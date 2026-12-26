<script setup lang="ts">
/**
 * Code à usage unique (S02, S06, M61) : une case par chiffre. La saisie avance d'une case,
 * Retour arrière revient, un collage remplit toutes les cases ; seuls les chiffres comptent.
 * `label` nomme le groupe et `digitLabel` chaque case (`{n}` reçoit son rang).
 */
import { computed, nextTick, ref } from 'vue';

const props = withDefaults(
    defineProps<{
        id: string;
        label: string;
        digitLabel: string;
        length?: number;
        error?: string;
        disabled?: boolean;
        autofocus?: boolean;
    }>(),
    { length: 6, error: undefined },
);

const emit = defineEmits<{ complete: [code: string] }>();
const model = defineModel<string>({ default: '' });

const boxes = ref<HTMLInputElement[]>([]);
const digits = computed(() => Array.from({ length: props.length }, (_, i) => model.value[i] ?? ''));

function setBox(el: unknown, index: number) {
    if (el instanceof HTMLInputElement) boxes.value[index] = el;
}

function focus(index: number) {
    void nextTick(() => boxes.value[Math.max(0, Math.min(index, props.length - 1))]?.focus());
}

function write(value: string, from: number) {
    const clean = value.replace(/\D/g, '');
    if (!clean) return;
    const chars = digits.value.slice();
    for (let i = 0; i < clean.length && from + i < props.length; i++) chars[from + i] = clean[i]!;
    const next = chars.join('').slice(0, props.length);
    model.value = next;
    focus(from + clean.length);
    if (next.length === props.length) emit('complete', next);
}

function onInput(event: Event, index: number) {
    const target = event.target as HTMLInputElement;
    const value = target.value;
    target.value = digits.value[index] ?? '';
    write(value, index);
}

function onKeydown(event: KeyboardEvent, index: number) {
    if (event.key === 'Backspace') {
        event.preventDefault();
        const chars = digits.value.slice();
        const at = chars[index] ? index : index - 1;
        if (at < 0) return;
        chars[at] = '';
        model.value = chars.join('');
        focus(at);
    } else if (event.key === 'ArrowLeft') {
        focus(index - 1);
    } else if (event.key === 'ArrowRight') {
        focus(index + 1);
    }
}

function onPaste(event: ClipboardEvent, index: number) {
    event.preventDefault();
    write(event.clipboardData?.getData('text') ?? '', index);
}

defineExpose({ focus: () => focus(model.value.length) });
</script>

<template>
    <div class="flex flex-col gap-1.5">
        <div
            :id="id"
            role="group"
            :aria-label="label"
            :aria-describedby="error ? `${id}-error` : undefined"
            class="flex gap-2"
        >
            <input
                v-for="(digit, index) in digits"
                :key="index"
                :ref="(el) => setBox(el, index)"
                :value="digit"
                type="text"
                inputmode="numeric"
                pattern="[0-9]*"
                maxlength="1"
                :autocomplete="index === 0 ? 'one-time-code' : 'off'"
                :autofocus="autofocus && index === 0"
                :disabled="disabled"
                :aria-label="digitLabel.replace('{n}', String(index + 1))"
                :aria-invalid="error ? true : undefined"
                :class="[
                    'h-14 w-full min-w-0 rounded-control border bg-surface-raised text-center text-2xl font-semibold text-text-primary transition-colors duration-150 ease-out',
                    'focus:border-[1.5px] focus:border-inverse focus:outline-none disabled:cursor-not-allowed disabled:opacity-60',
                    error ? 'border-[1.5px] border-danger focus:border-danger' : 'border-border',
                ]"
                @input="onInput($event, index)"
                @keydown="onKeydown($event, index)"
                @paste="onPaste($event, index)"
                @focus="($event.target as HTMLInputElement).select()"
            />
        </div>
        <p v-if="error" :id="`${id}-error`" role="alert" class="text-xs text-danger">{{ error }}</p>
    </div>
</template>
