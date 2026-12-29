import { usePage } from '@inertiajs/vue3';
import { computed } from 'vue';

import type { Capability, SharedProps } from '@contracts';

/** Les props partagées, typées (`HandleInertiaRequests`). */
export function useShared() {
    const page = usePage<SharedProps>();

    return computed(() => page.props);
}

/** La longueur minimale d'un nouveau mot de passe (`auth.password_min_length`, D-055). */
export function usePasswordMinLength() {
    const shared = useShared();

    return computed(() => shared.value.password_min_length);
}

/** `useCan('admin.access')` : la prop partagée `authz` contient-elle ce droit ? */
export function useCan(capability: Capability) {
    const shared = useShared();

    return computed(() => shared.value.authz.includes(capability));
}
