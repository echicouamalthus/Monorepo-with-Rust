import { ref } from 'vue';

import type { ConfirmRequest } from '../components/confirm';
import { useTranslate } from './useLocale';

/** La confirmation « Se déconnecter ? » (Pages/Interactions · Déconnexion), affichée par `ShellLayout`. */
export const logoutRequest = ref<ConfirmRequest | null>(null);

/** Ouvre la confirmation, depuis la barre latérale comme depuis le menu de l'avatar. */
export function useLogout() {
    const { t } = useTranslate();
    return () =>
        (logoutRequest.value = {
            title: t('core.logout.title'),
            description: t('core.logout.description'),
            confirmLabel: t('core.shell.logout'),
            icon: 'log-out',
            badgeIcon: 'log-out',
            badgeTone: 'neutral',
            href: '/logout',
            method: 'post',
        });
}
