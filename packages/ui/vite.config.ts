import vue from '@vitejs/plugin-vue';
import { defineConfig } from 'vite-plus';

// Le paquet n'est pas construit seul : apps/backend l'importe en source. Cette config sert aux
// tests de composants (`vp test`), au lint et au format, avec les réglages d'apps/backend.
export default defineConfig({
    lint: {
        options: { denyWarnings: true, typeAware: true, typeCheck: true },
    },
    fmt: {
        printWidth: 120,
        tabWidth: 4,
        singleQuote: true,
        ignorePatterns: ['**/*.md'],
    },
    plugins: [vue()],
    test: {
        environment: 'happy-dom',
        include: ['tests/**/*.test.ts'],
    },
});
