<script setup lang="ts">
/**
 * Bandeau d'impersonation (M90) : affiché en haut de toutes les pages quand un admin agit au nom
 * de l'utilisateur connecté. « Revenir à mon compte » ramène à la page d'où il est parti.
 */
import { router } from '@inertiajs/vue3';
import { computed } from 'vue';

import { BaseButton, BaseIcon } from '@app/ui';

import { asWho } from '../composables/elision';
import { useLocale, useTranslate } from '../composables/useLocale';
import { useShared } from '../composables/useShared';

const shared = useShared();
const impersonation = computed(() => shared.value.impersonation);
const user = computed(() => shared.value.user);
const { t } = useTranslate();
const { locale } = useLocale();

const who = computed(() => {
    const role = user.value?.role;
    const team = user.value?.team;
    if (role && team) return t('core.impersonation.role_team', { role, team });
    return role ?? team ?? '';
});
const since = computed(() => {
    const started = impersonation.value?.started_at;
    if (!started) return '';
    const time = new Intl.DateTimeFormat(locale.value, { hour: '2-digit', minute: '2-digit' }).format(
        new Date(started),
    );
    return t('core.impersonation.since', { time });
});

function leave() {
    router.delete('/impersonation');
}
</script>

<template>
    <div
        v-if="impersonation && user"
        class="mx-8 mt-5 flex items-center gap-4 rounded-card bg-inverse px-4 py-3 text-on-inverse"
        role="status"
    >
        <BaseIcon name="venetian-mask" :size="20" class="shrink-0" />
        <div class="flex min-w-0 flex-1 flex-col gap-0.5">
            <p class="text-sm font-semibold">
                {{ t('core.impersonation.acting_as', { who: asWho(locale, user.name) })
                }}<template v-if="who"> · {{ who }}</template>
            </p>
            <p class="text-xs opacity-70">
                {{ t('core.impersonation.origin', { name: impersonation.impersonator.name })
                }}<template v-if="since"> · {{ since }}</template> · {{ t('core.impersonation.rights') }}
            </p>
        </div>
        <BaseButton icon="undo-2" size="sm" @click="leave">{{ t('core.impersonation.leave') }}</BaseButton>
    </div>
</template>
