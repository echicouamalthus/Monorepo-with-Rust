import { useI18n } from 'vue-i18n';

import { useTranslate } from './useLocale';

/**
 * Une date de dernière activité comme dans S20 : « Il y a 5 min », « Aujourd'hui, 09:12 »,
 * « Hier, 18:40 », puis la date (« 12 déc. 2026 »). `null` : `never`, déjà traduit par la page.
 */
export function useLastSeen(): (value: string | null, never: string) => string {
    const { locale } = useI18n({ useScope: 'global' });
    const { t } = useTranslate();

    return (value, never) => {
        if (!value) return never;
        const date = new Date(value);
        const now = new Date();
        const minutes = Math.floor((now.getTime() - date.getTime()) / 60_000);
        if (minutes < 1) return t('core.time.just_now');
        if (minutes < 60) return t('core.time.minutes_ago', { count: minutes });

        const time = date.toLocaleTimeString(locale.value, { hour: '2-digit', minute: '2-digit' });
        const day = (d: Date) => new Date(d.getFullYear(), d.getMonth(), d.getDate()).getTime();
        const days = Math.round((day(now) - day(date)) / 86_400_000);
        if (days === 0) return t('core.time.today_at', { time });
        if (days === 1) return t('core.time.yesterday_at', { time });
        return date.toLocaleDateString(locale.value, { dateStyle: 'medium' });
    };
}
