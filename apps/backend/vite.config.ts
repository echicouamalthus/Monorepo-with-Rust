import inertia from '@inertiajs/vite';
import tailwindcss from '@tailwindcss/vite';
import vue from '@vitejs/plugin-vue';
import laravel from 'laravel-vite-plugin';
import { fileURLToPath } from 'node:url';
import { defineConfig, lazyPlugins } from 'vite-plus';

const contracts = fileURLToPath(new URL('../../packages/contracts/src', import.meta.url));

export default defineConfig({
    lint: {
        ignorePatterns: ['public/**', 'bootstrap/ssr/**', 'storage/**', 'target/**'],
        options: { denyWarnings: true, typeAware: true, typeCheck: true },
    },
    fmt: {
        printWidth: 120,
        tabWidth: 4,
        singleQuote: true,
        ignorePatterns: ['**/*.md', 'resources/views/**'],
    },
    plugins: lazyPlugins(() => [
        laravel({
            input: ['resources/js/app.ts'],
            refresh: ['resources/views/**'],
            // The Rust server uses HTTP by default.
            detectTls: false,
        }),
        inertia(),
        vue(),
        tailwindcss(),
        {
            // Les props des pages sont typées par `@contracts` (hors de la racine Vite) : sans cette
            // surveillance, le plugin Vue garde l'ancien contrat après `laravel contracts:export`.
            name: 'watch-contracts',
            configureServer(server) {
                server.watcher.add(contracts);
            },
        },
    ]),
    resolve: {
        // Types générés depuis Rust (`laravel contracts:export`).
        alias: { '@contracts': `${contracts}/index.ts` },
    },
    server: {
        host: 'localhost',
        // The app writes to storage/ and Cargo to target/: neither is a change to the frontend.
        watch: { ignored: ['**/storage/**', '**/target/**'] },
    },
});
