import { parseMessage } from '@app/i18n';
import { router } from '@inertiajs/vue3';
import { computed, watchEffect } from 'vue';
import { useI18n } from 'vue-i18n';

import { useShared } from './useShared';

/**
 * La langue courante (prop partagée `locale`, lue dans le cookie) et sa bascule. Elle règle
 * vue-i18n et `<html lang>` (04 §7) ; `app.html` pose déjà `lang` au premier rendu.
 */
export function useLocale() {
    const shared = useShared();
    const { locale: active } = useI18n({ useScope: 'global' });
    // La page d'erreur peut arriver sans props partagées : français par défaut.
    const locale = computed(() => shared.value.locale ?? 'fr');
    const locales = computed(() => shared.value.locales ?? []);

    watchEffect(() => {
        active.value = locale.value;
        document.documentElement.lang = locale.value;
    });

    function setLocale(next: string) {
        active.value = next;
        router.put('/preferences/locale', { locale: next }, { preserveScroll: true, preserveState: true });
    }

    return { locale, locales, setLocale };
}

/**
 * `tr(message)` traduit un message du serveur : une clé, avec ses valeurs éventuelles
 * (`users.invite.sent?count=3`, D-036). Un texte qui n'est pas une clé reste tel quel.
 */
export function useTranslate() {
    const i18n = useI18n({ useScope: 'global' });
    const { t } = i18n;

    function tr(message: string | null | undefined): string {
        if (!message) return '';
        const { key, params } = parseMessage(message);
        return i18n.te(key) ? t(key, params) : message;
    }

    return { t, tr };
}
