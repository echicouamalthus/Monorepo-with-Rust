import { router } from '@inertiajs/vue3';
import { onBeforeUnmount, onMounted } from 'vue';

import { useTranslate } from './useLocale';
import { showToast } from './useSoon';

/**
 * « Erreur d'enregistrement » : un envoi (POST, PUT, PATCH, DELETE) que le serveur n'a pas pu
 * traiter (5xx) ou pas reçu (réseau) ne remplace pas la page. La barre d'enregistrement garde les
 * modifications et un toast rouge l'annonce. Les lectures (GET) gardent le comportement d'Inertia.
 */
export function useSaveFailure() {
    const { t } = useTranslate();
    let sending = false;
    const stops: (() => void)[] = [];
    const fail = (description: string) => showToast({ title: t('core.save.failed'), description, variant: 'danger' });

    onMounted(() => {
        stops.push(
            router.on('start', (event) => {
                sending = event.detail.visit.method !== 'get';
            }),
            router.on('httpException', (event) => {
                if (!sending || event.detail.response.status < 500) return;
                event.preventDefault();
                fail(t('core.save.server'));
            }),
            router.on('networkError', (event) => {
                if (!sending) return;
                event.preventDefault();
                fail(t('core.save.unreachable'));
            }),
        );
    });
    onBeforeUnmount(() => stops.forEach((stop) => stop()));
}
