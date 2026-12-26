<script setup lang="ts">
/**
 * « Copier depuis un rôle » (M42) : ajoute les droits d'un autre rôle (la portée la plus large
 * l'emporte) ou les remplace tous. Rien n'est enregistré : l'éditeur reçoit le résultat, et
 * c'est « Enregistrer » qui l'envoie.
 */
import { computed, ref, watch } from 'vue';

import type { GridAction, RoleSummary } from '@contracts';
import { BaseButton, BaseIcon, BaseRadioGroup, BaseSelect, FormDialog } from '@app/ui';

import { useTranslate } from '../../../core/ui/composables/useLocale';
import { columnLabel, scopeLabel } from '../../../users/ui/file';
import type { Granted, GroupRows } from '../permissions';
import { merge, normalize, rowScope, toGranted } from '../permissions';

const props = defineProps<{
    label: string;
    sources: RoleSummary[];
    granted: Granted;
    groups: GroupRows[];
    columns: GridAction[];
}>();
const open = defineModel<boolean>('open', { default: false });
const emit = defineEmits<{ apply: [granted: Granted] }>();

const { t } = useTranslate();
const source = ref('');
const mode = ref('add');
watch(open, (value) => {
    if (!value) return;
    source.value = String(props.sources[0]?.id ?? '');
    mode.value = 'add';
});

const options = computed(() =>
    props.sources.map((role) => ({
        value: String(role.id),
        label:
            role.permissions.length === 1
                ? t('rbac.new.source_option_one', { label: role.label })
                : t('rbac.new.source_option', { label: role.label, count: role.permissions.length }),
    })),
);
// statiques: autorisé — « Ajouter » et « Remplacer » sont les deux modes fixes de M42.
const modes = computed(() => [
    { value: 'add', label: t('rbac.copy.add', { label: props.label }), description: t('rbac.copy.add_hint') },
    { value: 'replace', label: t('rbac.copy.replace', { label: props.label }) },
]);
const chosen = computed(() => props.sources.find((role) => String(role.id) === source.value));
const result = computed<Granted>(() => {
    if (!chosen.value) return props.granted;
    return normalize(props.groups, merge(props.granted, toGranted(chosen.value.permissions), mode.value === 'replace'));
});

const rank = { own: 1, team: 2, all: 3 } as const;
/** « + 5 permissions (dont Utilisateurs · créer), 2 portées élargies (Utilisateurs : Son équipe → Tout) ». */
const preview = computed(() => {
    const before = props.granted;
    const after = result.value;
    const rows = props.groups.flatMap((group) => group.resources);
    const entryName = (name: string) => {
        for (const row of rows) {
            const column = row.cells.findIndex((cell) => cell?.name === name);
            if (column >= 0) return `${t(row.label)} · ${t(columnLabel[props.columns[column]]).toLocaleLowerCase()}`;
            const other = row.others.find((entry) => entry.name === name);
            if (other) return t(other.label);
        }
        return name;
    };
    const added = Object.keys(after).filter((name) => !before[name]);
    const removed = Object.keys(before).filter((name) => !after[name]);
    const widened = rows
        .map((row) => ({ row, from: rowScope(row, before), to: rowScope(row, after) }))
        .filter(({ from, to }) => from && to && rank[to] > rank[from]);
    const parts: string[] = [];
    if (added.length) {
        const first = entryName(added[0]);
        parts.push(
            added.length === 1
                ? t('rbac.copy.added_one', { first })
                : t('rbac.copy.added', { count: added.length, first }),
        );
    }
    if (removed.length) {
        parts.push(
            removed.length === 1 ? t('rbac.copy.removed_one') : t('rbac.copy.removed', { count: removed.length }),
        );
    }
    if (widened.length) {
        const [{ row, from, to }] = widened;
        const values = {
            count: widened.length,
            resource: t(row.label),
            from: t(scopeLabel[from as string]),
            to: t(scopeLabel[to as string]),
        };
        parts.push(widened.length === 1 ? t('rbac.copy.widened_one', values) : t('rbac.copy.widened', values));
    }
    if (!parts.length) return t('rbac.copy.nothing', { label: props.label });
    return t('rbac.copy.preview', { changes: parts.join(', ') });
});

function submit() {
    emit('apply', result.value);
    open.value = false;
}
</script>

<template>
    <FormDialog
        v-model:open="open"
        :title="t('rbac.copy.title')"
        :description="t('rbac.copy.description')"
        :close-label="t('core.common.close')"
        @submit="submit"
    >
        <BaseSelect id="copy-source" v-model="source" :options="options" :label="t('rbac.copy.source')" />
        <BaseRadioGroup id="copy-mode" v-model="mode" :label="t('rbac.copy.mode')" :options="modes" />
        <p class="flex gap-2.5 rounded-xl bg-surface-raised px-3.5 py-3 text-[13px] leading-normal text-text-muted">
            <BaseIcon name="info" :size="16" class="mt-0.5 shrink-0" />{{ preview }}
        </p>
        <template #footer>
            <BaseButton variant="ghost" @click="open = false">{{ t('core.common.cancel') }}</BaseButton>
            <BaseButton type="submit" icon="check" :disabled="!chosen">{{ t('rbac.copy.submit') }}</BaseButton>
        </template>
    </FormDialog>
</template>
