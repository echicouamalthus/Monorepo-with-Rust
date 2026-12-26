import type { UserStatus } from '@contracts';

/** Couleur de la pastille de statut d'un compte (S20, S31) ; le libellé vient des clés ci-dessous. */
export const statusVariant: Record<UserStatus, 'success' | 'warning' | 'danger' | 'neutral'> = {
    active: 'success',
    invited: 'warning',
    suspended: 'danger',
    deactivated: 'neutral',
};

/** La clé du libellé d'un statut (écrite en entier pour `scripts/i18n.ts`). */
export const statusLabel: Record<UserStatus, string> = {
    active: 'users.status.active',
    invited: 'users.status.invited',
    suspended: 'users.status.suspended',
    deactivated: 'users.status.deactivated',
};
