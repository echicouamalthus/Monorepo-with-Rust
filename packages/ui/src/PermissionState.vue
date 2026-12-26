<script setup lang="ts">
/**
 * Atoms/Permission State : indicateur en lecture seule d'un droit (grille des permissions
 * effectives). `granted` cercle plein coché, `partial` demi-cercle (groupe accordé en partie),
 * `denied` cercle à point, `none` trait (aucune action de ce type pour la ressource). Ne se
 * clique pas ; `label` est lu par les lecteurs d'écran et sert d'infobulle.
 */
import { Check } from 'lucide-vue-next';

defineProps<{ state: 'granted' | 'partial' | 'denied' | 'none'; label: string }>();
</script>

<template>
    <span
        role="img"
        :aria-label="label"
        :title="label"
        class="inline-flex size-4.5 shrink-0 items-center justify-center"
    >
        <span
            v-if="state === 'granted'"
            class="flex size-4.5 items-center justify-center rounded-full bg-accent text-on-accent"
        >
            <Check :size="12" :stroke-width="3" aria-hidden="true" />
        </span>
        <span
            v-else-if="state === 'partial'"
            class="size-4.5 rounded-full border-[1.5px] border-accent bg-[linear-gradient(90deg,var(--color-accent)_50%,transparent_50%)]"
        />
        <span
            v-else-if="state === 'denied'"
            class="flex size-4.5 items-center justify-center rounded-full border-[1.5px] border-neutral-strong"
        >
            <span class="size-1.5 rounded-full bg-neutral-strong" />
        </span>
        <span v-else class="h-[1.5px] w-2.5 rounded-full bg-neutral-strong" />
    </span>
</template>
