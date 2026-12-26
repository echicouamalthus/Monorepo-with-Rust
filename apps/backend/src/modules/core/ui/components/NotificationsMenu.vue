<script setup lang="ts">
/**
 * La cloche de la topbar (Pages/Interactions · Notifications) : les dernières notifications, les
 * non lues marquées d'un point. Le serveur envoie pour l'instant celles de la maquette (D-116) :
 * « Tout marquer comme lu », les préférences, une ligne et le journal annoncent « Bientôt ».
 */
import { computed, onBeforeUnmount, onMounted, ref } from 'vue';

import { BaseIcon, BaseIconButton, BaseTooltip } from '@app/ui';

import { useTranslate } from '../composables/useLocale';
import { useShared } from '../composables/useShared';
import { useSoon } from '../composables/useSoon';

const shared = useShared();
const { t, tr } = useTranslate();
const soon = useSoon();

const open = ref(false);
const root = ref<HTMLElement | null>(null);
const notifications = computed(() => shared.value.notifications);
const unread = computed(() => notifications.value.filter((notification) => notification.unread).length);
const heading = computed(() =>
    unread.value === 0
        ? t('core.notifications.title')
        : unread.value === 1
          ? t('core.notifications.title_unread_one')
          : t('core.notifications.title_unread', { count: unread.value }),
);

function later() {
    open.value = false;
    soon();
}
function onPointerDown(event: PointerEvent) {
    if (open.value && root.value && !root.value.contains(event.target as Node)) open.value = false;
}
function onKeydown(event: KeyboardEvent) {
    if (event.key === 'Escape') open.value = false;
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
    <div ref="root" class="relative">
        <BaseIconButton
            icon="bell"
            variant="ghost"
            :label="t('core.shell.notifications')"
            aria-haspopup="dialog"
            :aria-expanded="open"
            @click="open = !open"
        />
        <div
            v-if="open"
            role="dialog"
            :aria-label="t('core.shell.notifications')"
            class="absolute top-full right-0 z-40 mt-2 w-[400px] overflow-hidden rounded-md border border-border bg-surface-raised shadow-lg"
        >
            <div class="flex items-center gap-3 px-5 py-4">
                <h2 class="flex-1 text-sm font-semibold">{{ heading }}</h2>
                <button
                    v-if="unread"
                    type="button"
                    class="text-xs font-medium text-accent-text hover:underline"
                    @click="later"
                >
                    {{ t('core.notifications.mark_all') }}
                </button>
                <BaseTooltip :label="t('core.notifications.preferences')">
                    <button
                        type="button"
                        :aria-label="t('core.notifications.preferences')"
                        class="flex size-8 items-center justify-center rounded-full bg-surface text-text-primary hover:bg-bg"
                        @click="later"
                    >
                        <BaseIcon name="settings" :size="16" />
                    </button>
                </BaseTooltip>
            </div>
            <p
                v-if="!notifications.length"
                class="border-t border-border px-5 py-8 text-center text-sm text-text-muted"
            >
                {{ t('core.notifications.empty') }}
            </p>
            <ul v-else>
                <li v-for="(notification, index) in notifications" :key="index" class="border-t border-border">
                    <button
                        type="button"
                        class="flex w-full items-start gap-3 px-5 py-3.5 text-left hover:bg-surface"
                        :class="notification.unread ? 'bg-surface/60' : ''"
                        @click="later"
                    >
                        <span
                            class="flex size-9 shrink-0 items-center justify-center rounded-full bg-surface text-text-primary"
                        >
                            <BaseIcon :name="notification.icon" :size="16" />
                        </span>
                        <span class="flex min-w-0 flex-1 flex-col gap-0.5">
                            <span class="text-[13px] font-medium">{{ tr(notification.title) }}</span>
                            <span class="text-xs text-text-muted">{{ tr(notification.detail) }}</span>
                        </span>
                        <span
                            v-if="notification.unread"
                            class="mt-1 size-2 shrink-0 rounded-full bg-accent"
                            :aria-label="t('core.notifications.unread')"
                        />
                    </button>
                </li>
            </ul>
            <button
                type="button"
                class="w-full border-t border-border px-5 py-3.5 text-center text-[13px] font-medium hover:bg-surface"
                @click="later"
            >
                {{ t('core.notifications.see_all') }}
            </button>
        </div>
    </div>
</template>
