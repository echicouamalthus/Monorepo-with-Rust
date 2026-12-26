import { usePage } from '@inertiajs/vue3';
import { computed } from 'vue';

import type { Capability, SharedProps } from '@contracts';

/** Les props partagées, typées (`HandleInertiaRequests`). */
export function useShared() {
    const page = usePage<SharedProps>();

    return computed(() => page.props);
}

/** `useCan('admin.access')` : la prop partagée `authz` contient-elle ce droit ? */
export function useCan(capability: Capability) {
    const shared = useShared();

    return computed(() => shared.value.authz.includes(capability));
}
