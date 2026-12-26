/** Une demande de confirmation posée par une page dans `ConfirmAction` (M43). */
export type ConfirmRequest = {
    title: string;
    description?: string;
    confirmLabel: string;
    /** Icône du bouton de confirmation (`trash-2` par défaut). */
    icon?: string;
    /** Icône de la pastille en tête de la boîte (`triangle-alert` par défaut). */
    badgeIcon?: string;
    /** `neutral` : pastille grise (déconnexion) ; `danger` par défaut. */
    badgeTone?: 'danger' | 'neutral';
    href: string;
    method?: 'delete' | 'post';
    /** Le corps de la requête (M34 envoie le nom recopié). */
    data?: Record<string, string>;
    /** Le mot à recopier avant de confirmer, et la consigne qui l'annonce. */
    expected?: string;
    expectedLabel?: string;
};
