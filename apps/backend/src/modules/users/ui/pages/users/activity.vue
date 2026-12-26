<script setup lang="ts">
/**
 * `GET /admin/users/{id}/activity` (S24 · Activité) : les 20 derniers événements du journal qui
 * concernent le compte, filtrés par genre. « Ouvrir le journal d'audit » annonce « Bientôt » jusqu'à S50.
 */
import { router } from '@inertiajs/vue3';
import { computed, ref, watch } from 'vue';

import type { PropsOf } from '@contracts';
import { BaseButton, BaseIcon, BaseSelect } from '@app/ui';

import { useLocale, useTranslate } from '../../../../core/ui/composables/useLocale';
import { useSoon } from '../../../../core/ui/composables/useSoon';
import UserFileLayout from '../../components/UserFileLayout.vue';
import { activityIcon, timeOf } from '../../file';

const props = defineProps<PropsOf<'users/users/activity'>>();

const { t, tr } = useTranslate();
const { locale } = useLocale();
const soon = useSoon();
const filter = ref(props.filter);

// « Aujourd'hui · 09:12 », « Hier · 17:40 », « 16 déc. · 11:05 », « 12 juin 2025 · 10:20 ».
function when(value: string): string {
    const date = new Date(value);
    const now = new Date();
    const day = (d: Date) => new Date(d.getFullYear(), d.getMonth(), d.getDate()).getTime();
    const days = Math.round((day(now) - day(date)) / 86_400_000);
    const time = timeOf(value, locale.value);
    if (days === 0) return t('users.activity.today', { time });
    if (days === 1) return t('users.activity.yesterday', { time });
    const options: Intl.DateTimeFormatOptions =
        date.getFullYear() === now.getFullYear()
            ? { day: 'numeric', month: 'short' }
            : { day: 'numeric', month: 'long', year: 'numeric' };
    return `${date.toLocaleDateString(locale.value, options)} · ${time}`;
}
const filters = computed(() => props.filter_options.map((option) => ({ ...option, label: tr(option.label) })));

watch(filter, (value) => {
    router.get(`${props.file.base_url}/activity`, value === 'all' ? {} : { filter: value }, {
        preserveState: true,
        preserveScroll: true,
        replace: true,
    });
});
</script>

<template>
    <UserFileLayout :file="file">
        <section class="flex flex-col gap-4 rounded-card bg-surface p-6">
            <div class="flex flex-wrap items-start justify-between gap-4">
                <div class="flex flex-col gap-1">
                    <h2 class="text-xl font-semibold">{{ t('users.activity.title', { name: file.first_name }) }}</h2>
                    <p class="text-[13px] text-text-muted">
                        {{ t('users.activity.subtitle', { name: file.first_name }) }}
                    </p>
                </div>
                <div class="flex items-center gap-2.5">
                    <div class="w-[200px]">
                        <BaseSelect
                            id="activity-filter"
                            v-model="filter"
                            :options="filters"
                            :aria-label="t('users.activity.filter')"
                        />
                    </div>
                    <BaseButton variant="secondary" icon="scroll-text" @click="soon">
                        {{ t('users.activity.open_audit') }}
                    </BaseButton>
                </div>
            </div>
            <p v-if="entries.length === 0" class="text-[13px] text-text-muted">{{ t('users.activity.empty') }}</p>
            <ul v-else class="flex flex-col">
                <li
                    v-for="entry in entries"
                    :key="entry.id"
                    class="flex items-start gap-4 border-t border-border py-4 first:border-t-0"
                >
                    <span class="flex size-9 shrink-0 items-center justify-center rounded-control bg-surface-raised">
                        <BaseIcon :name="activityIcon[entry.kind] ?? 'scroll-text'" :size="16" />
                    </span>
                    <span class="flex min-w-0 flex-1 flex-col gap-0.5 text-[13px]">
                        <span class="font-medium">{{ tr(entry.message) }}</span>
                        <span class="text-xs text-text-muted">{{
                            entry.actor ? t('users.activity.by', { name: entry.actor }) : t('users.activity.by_system')
                        }}</span>
                    </span>
                    <span class="text-xs whitespace-nowrap text-text-muted">{{ when(entry.at) }}</span>
                </li>
            </ul>
            <p class="border-t border-border pt-4 text-xs text-text-muted">
                {{ t('users.activity.count', { shown: entries.length, total, name: file.name }) }}
            </p>
        </section>
    </UserFileLayout>
</template>
