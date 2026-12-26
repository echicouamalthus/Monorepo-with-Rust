<script setup lang="ts">
/** `GET /admin` : le tableau de bord (S10). Page provisoire : les widgets arrivent en T7-06. */
import { useTranslate } from '../../composables/useLocale';
import ShellLayout from '../../layouts/ShellLayout.vue';

const { t } = useTranslate();
</script>

<template>
    <ShellLayout :title="t('core.admin_home.title')" :description="t('core.admin_home.description')" />
</template>
