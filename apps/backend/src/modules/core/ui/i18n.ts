import { messages } from '@app/i18n';
import { createI18n } from 'vue-i18n';

/**
 * Traductions du web (D-068) : fr.json et en.json de `@app/i18n`. La langue suit la prop
 * partagée `locale` (`useLocale`) ; le français sert de repli.
 */
export const i18n = createI18n({
    legacy: false,
    locale: 'fr',
    fallbackLocale: 'fr',
    messages,
});
