<script setup lang="ts">
/**
 * Menu de l'avatar (M01) : profil, permissions, thème et déconnexion. « Mon profil » ouvre S60
 * (`/account`), « Mes permissions » son onglet du même nom.
 */
import { router } from '@inertiajs/vue3';
import { computed, onBeforeUnmount, onMounted, ref } from 'vue';

import { useTranslate } from '../composables/useLocale';
import { useLogout } from '../composables/useLogout';
import { useShared } from '../composables/useShared';
import { useTheme } from '../composables/useTheme';
import { BaseAvatar, BaseIcon } from '@app/ui';

const shared = useShared();
const { theme, setTheme } = useTheme();
const { t } = useTranslate();
const askLogout = useLogout();

const open = ref(false);
const root = ref<HTMLElement | null>(null);

const user = computed(() => shared.value.user);
const dark = computed(() => theme.value === 'dark');

function go(href: string) {
    open.value = false;
    router.visit(href);
}

function logout() {
    open.value = false;
    askLogout();
}

function onPointerDown(event: PointerEvent) {
    if (open.value && root.value && !root.value.contains(event.target as Node)) {
        open.value = false;
    }
}

function onKeydown(event: KeyboardEvent) {
    if (event.key === 'Escape') {
        open.value = false;
    }
}

onMounted(() => {
    document.addEventListener('pointerdown', onPointerDown);
    document.addEventListener('keydown', onKeydown);
});
onBeforeUnmount(() => {
    document.removeEventListener('pointerdown', onPointerDown);
    document.removeEventListener('keydown', onKeydown);
});
</script>

<template>
    <div v-if="user" ref="root" class="relative">
        <button
            type="button"
            aria-haspopup="menu"
            :aria-expanded="open"
            class="flex items-center gap-3 rounded-pill text-left"
            @click="open = !open"
        >
            <BaseAvatar :name="user.name" :src="user.avatar_url" />
            <span class="hidden flex-col sm:flex">
                <span class="text-sm font-medium">{{ user.name }}</span>
                <span class="text-xs text-text-muted">{{ user.role ?? user.email }}</span>
            </span>
        </button>
        <div
            v-if="open"
            role="menu"
            class="absolute top-full right-0 z-40 mt-2 w-72 rounded-md border border-border bg-surface-raised p-2 shadow-lg"
        >
            <div class="flex items-center gap-3 border-b border-border px-2 pt-1 pb-3">
                <BaseAvatar :name="user.name" :src="user.avatar_url" />
                <span class="flex min-w-0 flex-col">
                    <span class="truncate text-sm font-medium">{{ user.name }}</span>
                    <span class="truncate text-xs text-text-muted">{{ user.email }}</span>
                </span>
            </div>
            <button
                type="button"
                role="menuitem"
                class="mt-1 flex w-full items-center gap-3 rounded-sm px-2 py-2.5 text-sm hover:bg-surface"
                @click="go('/account')"
            >
                <BaseIcon name="user" :size="16" />
                {{ t('core.user_menu.profile') }}
            </button>
            <button
                type="button"
                role="menuitem"
                class="flex w-full items-center gap-3 rounded-sm px-2 py-2.5 text-sm hover:bg-surface"
                @click="go('/account/roles')"
            >
                <BaseIcon name="shield-check" :size="16" />
                {{ t('core.user_menu.permissions') }}
            </button>
            <button
                type="button"
                role="menuitemcheckbox"
                :aria-checked="dark"
                class="flex w-full items-center gap-3 rounded-sm px-2 py-2.5 text-sm hover:bg-surface"
                @click="setTheme(dark ? 'light' : 'dark')"
            >
                <BaseIcon name="moon" :size="16" />
                <span class="flex-1 text-left">{{ t('core.user_menu.dark_theme') }}</span>
                <span
                    class="relative inline-flex h-6 w-11 shrink-0 rounded-pill transition-colors duration-150"
                    :class="dark ? 'bg-accent-strong' : 'bg-border'"
                >
                    <span
                        class="absolute top-1 size-4 rounded-full bg-white transition-transform duration-150"
                        :class="dark ? 'translate-x-6' : 'translate-x-1'"
                    />
                </span>
            </button>
            <button
                type="button"
                role="menuitem"
                class="mt-1 flex w-full items-center gap-3 rounded-sm border-t border-border px-2 py-2.5 text-sm hover:bg-surface"
                @click="logout"
            >
                <BaseIcon name="log-out" :size="16" />
                {{ t('core.shell.logout') }}
            </button>
        </div>
    </div>
</template>
