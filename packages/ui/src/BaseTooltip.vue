<script setup lang="ts">
/**
 * Infobulle (Atoms/Tooltip Label, M04) : nomme une icône seule ou précise un réglage. Elle
 * s'ouvre après 300 ms au survol et tout de suite au focus clavier ; Échap la ferme.
 */
import { TooltipContent, TooltipPortal, TooltipProvider, TooltipRoot, TooltipTrigger } from 'reka-ui';

withDefaults(defineProps<{ label: string; side?: 'top' | 'right' | 'bottom' | 'left' }>(), { side: 'top' });
</script>

<template>
    <TooltipProvider :delay-duration="300">
        <TooltipRoot>
            <TooltipTrigger as-child>
                <slot />
            </TooltipTrigger>
            <TooltipPortal>
                <TooltipContent
                    :side="side"
                    :side-offset="8"
                    class="z-60 max-w-64 rounded-sm bg-inverse px-2.5 py-1.5 text-xs font-medium text-on-inverse shadow-lg"
                >
                    {{ label }}
                </TooltipContent>
            </TooltipPortal>
        </TooltipRoot>
    </TooltipProvider>
</template>
