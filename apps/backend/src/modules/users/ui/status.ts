import type { InvitationStatus } from '@contracts';

// Le statut d'un compte appartient à `auth` : S31 (module `teams`) l'affiche aussi.
export { statusLabel, statusVariant } from '../../auth/ui/status';

/** Pastille d'une invitation (S27). */
export const invitationVariant: Record<InvitationStatus, 'success' | 'warning' | 'danger' | 'neutral'> = {
    pending: 'warning',
    expired: 'danger',
    accepted: 'success',
    revoked: 'neutral',
};

export const invitationLabel: Record<InvitationStatus, string> = {
    pending: 'users.invitation_status.pending',
    expired: 'users.invitation_status.expired',
    accepted: 'users.invitation_status.accepted',
    revoked: 'users.invitation_status.revoked',
};
