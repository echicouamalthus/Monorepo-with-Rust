<script setup lang="ts">
/**
 * Menu d'actions d'une ligne (M20, « Pages/Interactions · Menu d'une ligne ») : bouton ⋯ rond,
 * liste de 240 px en surface bordée, séparateur `ActionMenuSeparator` avant l'action à risque.
 * Les entrées sont des `ActionMenuItem` en slot. `label` nomme le bouton et son infobulle.
 */
import { Ellipsis } from 'lucide-vue-next';
import { DropdownMenuContent, DropdownMenuPortal, DropdownMenuRoot, DropdownMenuTrigger } from 'reka-ui';

import BaseTooltip from './BaseTooltip.vue';

defineProps<{ label: string }>();
</script>

<template>
    <DropdownMenuRoot :modal="false">
        <BaseTooltip :label="label">
            <DropdownMenuTrigger
                :aria-label="label"
                class="inline-flex size-8 items-center justify-center rounded-full text-text-muted transition-colors duration-150 hover:bg-surface-raised hover:text-text-primary data-[state=open]:bg-surface-raised data-[state=open]:text-text-primary"
            >
                <Ellipsis :size="16" />
            </DropdownMenuTrigger>
        </BaseTooltip>
        <DropdownMenuPortal>
            <DropdownMenuContent
                align="end"
                :side-offset="6"
                class="z-60 flex w-[240px] flex-col rounded-md border border-border bg-surface p-1.5 shadow-[0_12px_32px_#00000055]"
            >
                <slot />
            </DropdownMenuContent>
        </DropdownMenuPortal>
    </DropdownMenuRoot>
</template>
