import '../css/shell.css';
import { autoHideScrollbars } from '@app/ui';
import { createInertiaApp, router } from '@inertiajs/vue3';
import type { DefineComponent } from 'vue';

import { i18n } from '../../src/modules/core/ui/i18n';

// Les pages vivent dans les modules : "core/admin/home" → src/modules/core/ui/pages/admin/home.vue
const pages = import.meta.glob<{ default: DefineComponent }>('../../src/modules/*/ui/pages/**/*.vue');

function pagePath(name: string): string {
    const [module, ...page] = name.split('/');

    return `../../src/modules/${module}/ui/pages/${page.join('/')}.vue`;
}

void createInertiaApp({
    serverHead: true,
    resolve: async (name) => {
        const loader = pages[pagePath(name)];

        if (!loader) {
            throw new Error(`Page Inertia introuvable : ${name} (${pagePath(name)})`);
        }

        return (await loader()).default;
    },
    withApp(app, { page }) {
        i18n.global.locale.value = page.props.locale === 'en' ? 'en' : 'fr';
        app.use(i18n);
    },
    progress: {
        color: '#FF1616',
    },
});

if (typeof document !== 'undefined') {
    autoHideScrollbars();
}

if (import.meta.env.DEV && typeof document !== 'undefined') {
    document.addEventListener('laravel:restarted', (event) => {
        event.preventDefault();
        router.reload();
    });
}
