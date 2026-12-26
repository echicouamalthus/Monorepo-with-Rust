<script setup lang="ts">
/**
 * Interrupteur (Atoms/Toggle). Éteint : rail bordé et pouce `text-muted` ; allumé : rail
 * `accent` et pouce blanc. Chaque état garde 3:1 contre son fond dans les deux thèmes (04 §7).
 */
import { SwitchRoot, SwitchThumb } from 'reka-ui';

defineProps<{ label: string; id?: string; name?: string; disabled?: boolean }>();

const model = defineModel<boolean>({ default: false });
</script>

<template>
    <SwitchRoot
        :id="id"
        v-model="model"
        :name="name"
        :disabled="disabled"
        :aria-label="label"
        class="group relative inline-flex h-6 w-11 shrink-0 items-center rounded-pill border-2 border-text-muted bg-surface-raised transition-colors duration-150 data-disabled:cursor-not-allowed data-disabled:opacity-50 data-[state=checked]:border-accent data-[state=checked]:bg-accent"
    >
        <SwitchThumb
            class="block size-4 translate-x-0.5 rounded-full bg-text-muted transition-transform duration-150 data-[state=checked]:translate-x-5.5 data-[state=checked]:bg-on-accent"
        />
    </SwitchRoot>
</template>
