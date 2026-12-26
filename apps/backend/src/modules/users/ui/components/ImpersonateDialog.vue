<script setup lang="ts">
/**
 * « Naviguer en tant que » (M91) : ce que l'admin va voir, ce qui est tracé, comment revenir.
 * La liste (S20) ne propose l'entrée que pour un autre compte, ni super-administrateur.
 */
import { router } from '@inertiajs/vue3';
import { computed, ref } from 'vue';

import type { UserRow } from '@contracts';
import { BaseButton, BaseIcon, FormDialog } from '@app/ui';

import { asWho } from '../../../core/ui/composables/elision';
import { useLocale, useTranslate } from '../../../core/ui/composables/useLocale';

const props = defineProps<{ user: UserRow | null }>();
const open = defineModel<boolean>('open', { default: false });

const { t } = useTranslate();
const { locale } = useLocale();
const sending = ref(false);

const firstName = computed(() => props.user?.name.split(' ')[0] ?? '');
const rights = computed(() => {
    const user = props.user;
    if (!user) return '';
    const roles = new Intl.ListFormat(locale.value, { type: 'conjunction' }).format(
        user.roles.map((role) => role.label),
    );
    const who = user.team
        ? t('users.impersonate.role_team', { roles, team: user.team })
        : t('users.impersonate.role_only', { roles });
    return `${who} ${t('users.impersonate.rights_hint')}`;
});
// statiques: autorisé — les trois points de la fenêtre M91 sont son texte fixe, pas une liste métier.
const points = computed(() => [
    { icon: 'shield-check', title: t('users.impersonate.rights_title'), text: rights.value },
    { icon: 'scroll-text', title: t('users.impersonate.traced_title'), text: t('users.impersonate.traced_hint') },
    { icon: 'undo-2', title: t('users.impersonate.back_title'), text: t('users.impersonate.back_hint') },
]);

function submit() {
    if (!props.user) return;
    router.post(
        `/admin/users/${props.user.id}/impersonate`,
        {},
        {
            onStart: () => (sending.value = true),
            onFinish: () => (sending.value = false),
        },
    );
}
</script>

<template>
    <FormDialog
        v-model:open="open"
        :title="t('users.impersonate.title', { who: asWho(locale, user?.name ?? '') })"
        :description="t('users.impersonate.description')"
        :close-label="t('core.common.close')"
        :width="540"
        @submit="submit"
    >
        <ul class="flex flex-col gap-4">
            <li v-for="point in points" :key="point.icon" class="flex gap-3">
                <span class="flex size-8 shrink-0 items-center justify-center rounded-lg bg-surface-raised">
                    <BaseIcon :name="point.icon" :size="16" />
                </span>
                <span class="flex flex-col gap-1">
                    <span class="text-sm font-semibold">{{ point.title }}</span>
                    <span class="text-[13px] leading-normal text-text-muted">{{ point.text }}</span>
                </span>
            </li>
        </ul>
        <p class="flex gap-2.5 rounded-xl bg-surface-raised px-3.5 py-3 text-xs leading-normal text-text-muted">
            <BaseIcon name="info" :size="16" class="mt-0.5 shrink-0" />{{ t('users.impersonate.limits') }}
        </p>
        <template #footer>
            <BaseButton variant="ghost" @click="open = false">{{ t('core.common.cancel') }}</BaseButton>
            <BaseButton type="submit" icon="venetian-mask" :loading="sending">
                {{ t('users.impersonate.submit', { who: asWho(locale, firstName) }) }}
            </BaseButton>
        </template>
    </FormDialog>
</template>
