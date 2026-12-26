<script setup lang="ts">
/**
 * `GET /admin/users/{id}/sessions` (S23 · Sessions) : appareils connectés, fermeture d'une session
 * web sans confirmation, de toutes par M26 ; historique des 10 dernières tentatives de connexion.
 * Un appareil mobile se ferme avec « toutes » : son « Déconnecter » seul annonce « Bientôt ».
 */
import { router } from '@inertiajs/vue3';
import { ref } from 'vue';

import type { DeviceSession, LoginAttempt, PropsOf } from '@contracts';
import { BaseBadge, BaseButton, BaseIcon } from '@app/ui';

import { useLastSeen } from '../../../../core/ui/composables/useLastSeen';
import { useLocale, useTranslate } from '../../../../core/ui/composables/useLocale';
import { useSoon } from '../../../../core/ui/composables/useSoon';
import UserFileLayout from '../../components/UserFileLayout.vue';
import { timeOf } from '../../file';

const props = defineProps<PropsOf<'users/users/sessions'>>();

const { t, tr } = useTranslate();
const { locale } = useLocale();
const lastSeen = useLastSeen();
const soon = useSoon();
const layout = ref<InstanceType<typeof UserFileLayout> | null>(null);

const dayOf = (date: Date) => new Date(date.getFullYear(), date.getMonth(), date.getDate()).getTime();
const daysAgo = (value: string) => Math.round((dayOf(new Date()) - dayOf(new Date(value))) / 86_400_000);
const dayMonth = (value: string) =>
    new Date(value).toLocaleDateString(locale.value, { day: 'numeric', month: 'short' });

// « Ouverte aujourd'hui à 09:12 », « Ouverte le 15 déc. à 07:40 ».
function opened(session: DeviceSession): string | null {
    if (!session.opened_at) return null;
    const time = timeOf(session.opened_at, locale.value);
    return daysAgo(session.opened_at) === 0
        ? t('users.sessions.opened_today', { time })
        : t('users.sessions.opened_on', { date: dayMonth(session.opened_at), time });
}

// « Aujourd'hui 09:12 », « Hier 08:12 », « 15 déc. 07:40 ».
function attemptDate(attempt: LoginAttempt): string {
    const time = timeOf(attempt.at, locale.value);
    const days = daysAgo(attempt.at);
    if (days === 0) return t('users.sessions.today', { time });
    if (days === 1) return t('users.sessions.yesterday', { time });
    return `${dayMonth(attempt.at)} ${time}`;
}

function result(attempt: LoginAttempt): string {
    if (!attempt.success) return tr(attempt.reason);
    return attempt.mfa ? t('users.sessions.success_mfa') : t('users.sessions.success');
}

function close(session: DeviceSession) {
    if (!session.id) return soon();
    router.delete(`${props.file.base_url}/sessions/${session.id}`, { preserveScroll: true });
}
</script>

<template>
    <UserFileLayout ref="layout" :file="file">
        <section class="flex flex-col gap-4 rounded-card bg-surface p-6">
            <div class="flex flex-wrap items-start justify-between gap-4">
                <div class="flex flex-col gap-1">
                    <h2 class="text-xl font-semibold">
                        {{ t('users.sessions.title', { count: file.sessions.length }) }}
                    </h2>
                    <p class="text-[13px] text-text-muted">
                        {{ t('users.sessions.subtitle', { name: file.first_name }) }}
                    </p>
                </div>
                <BaseButton
                    v-if="file.can.update && file.sessions.length > 0"
                    variant="secondary"
                    icon="log-out"
                    @click="layout?.signOutAll()"
                >
                    {{ t('users.sessions.sign_out_all') }}
                </BaseButton>
            </div>
            <p v-if="file.sessions.length === 0" class="text-[13px] text-text-muted">{{ t('users.sessions.none') }}</p>
            <ul v-else class="flex flex-col gap-2">
                <li
                    v-for="session in file.sessions"
                    :key="`${session.kind}-${session.id}`"
                    class="grid grid-cols-[minmax(0,1fr)_200px_140px_auto] items-center gap-4 rounded-xl bg-surface-raised px-4 py-3"
                >
                    <span class="flex min-w-0 items-center gap-3">
                        <span class="flex size-9 shrink-0 items-center justify-center rounded-control bg-surface">
                            <BaseIcon :name="session.kind === 'mobile' ? 'smartphone' : 'laptop'" :size="16" />
                        </span>
                        <span class="flex min-w-0 flex-col gap-0.5">
                            <span class="truncate text-sm font-medium">{{ tr(session.device) }}</span>
                            <span v-if="session.city || session.ip_address" class="truncate text-xs text-text-muted">{{
                                [session.city, session.ip_address].filter(Boolean).join(' · ')
                            }}</span>
                        </span>
                    </span>
                    <span class="text-xs text-text-muted">{{ opened(session) ?? '' }}</span>
                    <span
                        v-if="layout?.activeNow(session)"
                        class="text-xs font-medium whitespace-nowrap text-success"
                        >{{ t('users.sessions.active_now') }}</span
                    >
                    <span v-else class="text-xs whitespace-nowrap text-text-muted">{{
                        lastSeen(session.last_active_at, t('users.sessions.never_used'))
                    }}</span>
                    <BaseButton
                        v-if="file.can.update && !session.current"
                        variant="ghost"
                        size="sm"
                        icon="log-out"
                        @click="close(session)"
                    >
                        {{ t('users.sessions.close') }}
                    </BaseButton>
                    <span v-else />
                </li>
            </ul>
        </section>

        <section class="flex flex-col gap-4 rounded-card bg-surface p-6">
            <div class="flex flex-col gap-1">
                <h2 class="text-xl font-semibold">{{ t('users.sessions.history_title') }}</h2>
                <p class="text-[13px] text-text-muted">{{ t('users.sessions.history_subtitle') }}</p>
            </div>
            <p v-if="history.length === 0" class="text-[13px] text-text-muted">{{ t('users.sessions.no_history') }}</p>
            <table v-else class="w-full text-[13px]">
                <tbody>
                    <tr
                        v-for="(attempt, index) in history"
                        :key="index"
                        class="border-t border-border first:border-t-0"
                    >
                        <td class="py-3 pr-4 whitespace-nowrap">{{ attemptDate(attempt) }}</td>
                        <td class="py-3 pr-4">{{ tr(attempt.device) }}</td>
                        <td class="py-3 pr-4 text-text-muted">{{ attempt.city ?? attempt.ip_address ?? '—' }}</td>
                        <td class="py-3 text-right">
                            <BaseBadge :variant="attempt.success ? 'success' : 'danger'" dot>
                                {{ result(attempt) }}
                            </BaseBadge>
                        </td>
                    </tr>
                </tbody>
            </table>
        </section>
    </UserFileLayout>
</template>
