<script setup lang="ts" generic="T">
/**
 * Pied d'une liste paginée (`PageOf<T>`, Molecules/Pagination) : rang affiché et pages numérotées
 * envoyées par le serveur. `summary` remplace le rang générique (« 1–7 sur 48 utilisateurs »).
 */
import type { PageOf } from '@contracts';
import { PaginationBar } from '@app/ui';

import { useTranslate } from '../composables/useLocale';

defineProps<{ page: PageOf<T>; summary?: string }>();

const { t } = useTranslate();
</script>

<template>
    <PaginationBar
        v-if="page.total > 0"
        :label="t('core.pagination.label')"
        :summary="summary ?? t('core.pagination.range', { from: page.from, to: page.to, total: page.total })"
        :previous-label="t('core.pagination.previous')"
        :next-label="t('core.pagination.next')"
        :prev-url="page.prev_url"
        :next-url="page.next_url"
        :links="page.links"
    />
</template>
