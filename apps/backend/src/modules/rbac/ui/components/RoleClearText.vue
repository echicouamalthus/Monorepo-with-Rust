<script setup lang="ts">
/**
 * Panneau « En clair » de l'éditeur (S41) : ce que le rôle peut et ne peut pas faire, en phrases
 * construites depuis le catalogue (verbe des colonnes cochées, ressource, portée). Il suit les
 * cases avant même l'enregistrement.
 */
import { computed } from 'vue';

import type { GridAction } from '@contracts';
import { BaseIcon } from '@app/ui';

import { useLocale, useTranslate } from '../../../core/ui/composables/useLocale';
import { listOf } from '../format';
import type { Granted, GroupRows } from '../permissions';
import { rowScope } from '../permissions';

const props = defineProps<{ groups: GroupRows[]; granted: Granted; columns: GridAction[]; everything?: boolean }>();

const { t } = useTranslate();
const { locale } = useLocale();

const verb: Record<GridAction, string> = {
    view: 'rbac.clear.verbs.view',
    create: 'rbac.clear.verbs.create',
    update: 'rbac.clear.verbs.update',
    delete: 'rbac.clear.verbs.delete',
    export: 'rbac.clear.verbs.export',
    approve: 'rbac.clear.verbs.approve',
    other: 'rbac.clear.verbs.other',
};
const scopePhrase: Record<string, string> = {
    own: 'rbac.clear.scope.own',
    team: 'rbac.clear.scope.team',
    all: 'rbac.clear.scope.all',
};
const capital = (text: string) => text.charAt(0).toLocaleUpperCase(locale.value) + text.slice(1);
const disjunction = (items: string[]) => new Intl.ListFormat(locale.value, { type: 'disjunction' }).format(items);

const lines = computed(() => {
    const can: string[] = [];
    const cannot: string[] = [];
    for (const row of props.groups.flatMap((group) => group.resources)) {
        const scope = rowScope(row, props.granted);
        const object = t(row.object);
        const granted: string[] = [];
        const missing: string[] = [];
        row.cells.forEach((entry, column) => {
            if (!entry) return;
            (props.granted[entry.name] ? granted : missing).push(t(verb[props.columns[column]]));
        });
        if (granted.length && scope)
            can.push(`${capital(listOf(granted, locale.value))} ${object} ${t(scopePhrase[scope])}`);
        for (const other of row.others) {
            const mine = props.granted[other.name];
            if (mine)
                can.push(
                    mine === 'all' ? capital(t(other.label)) : `${capital(t(other.label))} ${t(scopePhrase[mine])}`,
                );
            else cannot.push(capital(t(other.label)));
        }
        if (!scope) cannot.unshift(capital(t('rbac.clear.no_access', { object })));
        else if (missing.length) cannot.push(`${capital(disjunction(missing))} ${object}`);
    }
    return { can, cannot };
});
</script>

<template>
    <section class="flex flex-col gap-4 rounded-card bg-surface p-6">
        <h2 class="text-lg font-semibold">{{ t('rbac.clear.title') }}</h2>
        <div class="flex flex-col gap-3">
            <h3 class="text-[11px] font-semibold tracking-wider text-text-muted uppercase">
                {{ t('rbac.clear.can') }}
            </h3>
            <ul class="flex flex-col gap-3 text-[13px] leading-normal">
                <li v-if="everything" class="flex gap-2.5">
                    <BaseIcon name="check" :size="16" class="mt-0.5 shrink-0 text-success" />{{
                        t('rbac.clear.everything')
                    }}
                </li>
                <template v-else>
                    <li v-for="line in lines.can" :key="line" class="flex gap-2.5">
                        <BaseIcon name="check" :size="16" class="mt-0.5 shrink-0 text-success" />{{ line }}
                    </li>
                    <li v-if="lines.can.length === 0" class="text-text-muted">{{ t('rbac.clear.can_nothing') }}</li>
                </template>
            </ul>
        </div>
        <div v-if="!everything && lines.cannot.length" class="flex flex-col gap-3">
            <h3 class="text-[11px] font-semibold tracking-wider text-text-muted uppercase">
                {{ t('rbac.clear.cannot') }}
            </h3>
            <ul class="flex flex-col gap-3 text-[13px] leading-normal">
                <li v-for="line in lines.cannot" :key="line" class="flex gap-2.5">
                    <BaseIcon name="x" :size="16" class="mt-0.5 shrink-0 text-accent-text" />{{ line }}
                </li>
            </ul>
        </div>
    </section>
</template>
