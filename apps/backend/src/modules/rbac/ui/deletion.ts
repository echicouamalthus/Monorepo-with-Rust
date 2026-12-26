/**
 * « Suppression de rôle » (M43) : un rôle sans titulaire (RG-10) dont on recopie le nom en
 * majuscules avant de confirmer ; la description dit ce qui disparaît avec lui.
 */
import type { RoleSummary } from '@contracts';

import type { ConfirmRequest } from '../../core/ui/components/confirm';
import { useLocale, useTranslate } from '../../core/ui/composables/useLocale';

export function useRoleDeletion() {
    const { t } = useTranslate();
    const { locale } = useLocale();

    return (role: RoleSummary): ConfirmRequest => {
        const count = role.permissions.length;
        const expected = role.label.toLocaleUpperCase(locale.value);
        return {
            title: t('rbac.delete.title', { label: role.label }),
            description:
                count === 0
                    ? t('rbac.delete.description_none')
                    : count === 1
                      ? t('rbac.delete.description_one')
                      : t('rbac.delete.description', { count }),
            confirmLabel: t('rbac.delete.confirm'),
            href: `/admin/roles/${role.id}`,
            expected,
            expectedLabel: t('rbac.delete.expected', { name: expected }),
        };
    };
}
