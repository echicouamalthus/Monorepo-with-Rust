import { useI18n } from 'vue-i18n';

/** Date lisible dans la langue de l'interface, ex. « 7 déc. 2026 » ou « Dec 7, 2026 ». */
export function formatDate(value: string | null, locale: string): string {
    return value ? new Date(value).toLocaleDateString(locale, { dateStyle: 'medium' }) : '';
}

/** `formatDate` réglé sur la langue courante de vue-i18n. */
export function useFormatDate(): (value: string | null) => string {
    const { locale } = useI18n({ useScope: 'global' });
    return (value) => formatDate(value, locale.value);
}
