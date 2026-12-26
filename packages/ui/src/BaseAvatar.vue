<script setup lang="ts">
/** Avatar (Atoms/Avatar) : la photo si elle charge, sinon les initiales sur fond neutre. */
import { AvatarFallback, AvatarImage, AvatarRoot } from 'reka-ui';
import { computed } from 'vue';

const props = withDefaults(defineProps<{ name: string; src?: string | null; size?: 'sm' | 'md' | 'lg' | 'xl' }>(), {
    size: 'md',
});

const initials = computed(() =>
    props.name
        .split(/\s+/)
        .filter(Boolean)
        .slice(0, 2)
        .map((part) => part[0]!.toUpperCase())
        .join(''),
);
// `xl` : l'aperçu de la photo de profil (96 px).
const sizes = { sm: 'size-7 text-[10px]', md: 'size-10 text-sm', lg: 'size-16 text-lg', xl: 'size-24 text-[32px]' };
</script>

<template>
    <AvatarRoot
        class="inline-flex shrink-0 items-center justify-center overflow-hidden rounded-full bg-neutral-soft font-semibold text-on-inverse select-none"
        :class="sizes[size]"
    >
        <AvatarImage v-if="src" :src="src" :alt="name" class="size-full object-cover" />
        <AvatarFallback :aria-label="name" role="img">{{ initials }}</AvatarFallback>
    </AvatarRoot>
</template>
