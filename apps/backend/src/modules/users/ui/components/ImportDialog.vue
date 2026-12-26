<script setup lang="ts">
/**
 * S26 « Importer des utilisateurs » (D-057). « Importer » ouvre le sélecteur de fichiers ; une
 * fois le fichier lu par le serveur, la fenêtre s'ouvre à l'étape « Vérification » : fichier,
 * colonnes reconnues, lignes ignorées et leur motif, puis inviter ou créer sans invitation. Le
 * même fichier repart à l'import, revérifié. Le toast E22 « Import terminé » propose le rapport
 * des lignes ignorées, construit ici en CSV.
 */
import { router, useForm } from '@inertiajs/vue3';
import { computed, ref, watch } from 'vue';

import type { ImportPreview, ImportResult } from '@contracts';
import { BaseButton, BaseIcon, BaseRadioGroup, FormDialog } from '@app/ui';

import { useTranslate } from '../../../core/ui/composables/useLocale';
import { useShared } from '../../../core/ui/composables/useShared';
import { showToast } from '../../../core/ui/composables/useSoon';
import { csvCell, downloadCsv } from '../bulk';

const props = defineProps<{ ttlDays: number; template: string }>();

const { t, tr } = useTranslate();
const shared = useShared();
const open = ref(false);
const picker = ref<HTMLInputElement | null>(null);
const preview = ref<ImportPreview | null>(null);
const reading = ref(false);
const form = useForm<{ file: File | null; mode: string }>({ file: null, mode: 'invite' });

const plural = (count: number, one: string, many: string, params: Record<string, unknown> = {}) =>
    t(count === 1 ? one : many, { count, ...params });

/** Ouvre le sélecteur de fichiers (bouton « Importer », « Changer de fichier »). */
function pick() {
    if (picker.value) {
        picker.value.value = '';
        picker.value.click();
    }
}
defineExpose({ pick });

function chosen(event: Event) {
    const file = (event.target as HTMLInputElement).files?.[0];
    if (!file) return;
    reading.value = true;
    router.post(
        '/admin/users/imports/preview',
        { file },
        {
            forceFormData: true,
            preserveScroll: true,
            preserveState: true,
            onSuccess: () => {
                const read = shared.value.flash.import_preview;
                if (!read) return;
                preview.value = read;
                form.file = file;
                if (!open.value) form.mode = 'invite';
                form.clearErrors();
                open.value = true;
            },
            onError: (errors) => showToast({ title: tr(errors.file ?? Object.values(errors)[0]), variant: 'danger' }),
            onFinish: () => (reading.value = false),
        },
    );
}

const ready = computed(() => preview.value?.ready ?? 0);
// statiques: autorisé — les deux suites possibles d'un import sont un choix fixe de S26, pas une liste métier.
const modes = computed(() => [
    {
        value: 'invite',
        label: plural(ready.value, 'users.import.mode_invite_one', 'users.import.mode_invite_many'),
        description: t('users.import.mode_invite_hint', { days: props.ttlDays }),
    },
    { value: 'silent', label: t('users.import.mode_silent'), description: t('users.import.mode_silent_hint') },
]);
const summary = computed(() => {
    if (!preview.value) return '';
    const parts = plural(ready.value, 'users.import.ready_one', 'users.import.ready_many');
    const ignored = preview.value.ignored;
    if (!ignored.length) return `${parts}.`;
    const lines = ignored.map((entry) => t('users.import.line', { line: entry.line, reason: tr(entry.reason) }));
    return `${parts} · ${plural(ignored.length, 'users.import.ignored_one', 'users.import.ignored_many')} : ${lines.join(' · ')}.`;
});
// statiques: autorisé — les trois étapes de S26 sont la structure de la fenêtre, pas une liste métier.
const steps = computed(() => [
    { number: 1, label: t('users.import.step_file'), state: 'done' },
    { number: 2, label: t('users.import.step_check'), state: 'current' },
    { number: 3, label: t('users.import.step_import'), state: 'next' },
]);

function submit() {
    if (!form.file || ready.value === 0 || form.processing) return;
    form.post('/admin/users/imports', {
        forceFormData: true,
        preserveScroll: true,
        onSuccess: () => (open.value = false),
        onError: (errors) => {
            if (errors.file) showToast({ title: tr(errors.file), variant: 'danger' });
        },
    });
}

function downloadTemplate() {
    downloadCsv(t('users.import.template_file'), props.template);
}

function report(result: ImportResult) {
    const rows = result.ignored.map((entry) => `${entry.line},${csvCell(tr(entry.reason))}`);
    downloadCsv(
        t('users.import.report_file'),
        [`${t('users.import.report_line')},${t('users.import.report_reason')}`, ...rows].join('\n') + '\n',
    );
}

// E22 : le toast « Import terminé », et le rapport quand des lignes ont été ignorées.
watch(
    () => shared.value.flash.import_result,
    (result) => {
        if (!result) return;
        const title =
            result.created === 0
                ? t('users.import.done_none')
                : plural(result.created, 'users.import.done_one', 'users.import.done_many');
        const done =
            result.mode === 'invite'
                ? plural(result.created, 'users.import.invited_one', 'users.import.invited_many')
                : plural(result.created, 'users.import.silent_one', 'users.import.silent_many');
        const ignored = result.ignored.length
            ? ` · ${plural(result.ignored.length, 'users.import.ignored_one', 'users.import.ignored_many')}`
            : '';
        showToast({
            title,
            description: `${done}${ignored}.`,
            action: result.ignored.length ? { label: t('users.import.report'), run: () => report(result) } : undefined,
        });
    },
    { immediate: true },
);
</script>

<template>
    <input ref="picker" type="file" accept=".csv,text/csv" class="hidden" @change="chosen" />
    <FormDialog
        v-model:open="open"
        :title="t('users.import.title')"
        :description="t('users.import.description')"
        :close-label="t('core.common.close')"
        :width="620"
        @submit="submit"
    >
        <template v-if="preview">
            <ol class="flex items-center gap-2">
                <template v-for="step in steps" :key="step.number">
                    <li v-if="step.number > 1" aria-hidden="true" class="h-px w-10 bg-border" />
                    <li
                        class="flex items-center gap-2 text-[13px]"
                        :class="[
                            step.state === 'next' ? 'font-medium text-text-muted' : 'text-text-primary',
                            step.state === 'current' ? 'font-semibold' : 'font-medium',
                        ]"
                        :aria-current="step.state === 'current' ? 'step' : undefined"
                    >
                        <span
                            class="flex size-[22px] items-center justify-center rounded-full text-[11px] font-bold"
                            :class="
                                step.state === 'next' ? 'bg-surface-raised text-text-muted' : 'bg-accent text-on-accent'
                            "
                            >{{ step.number }}</span
                        >{{ step.label }}
                    </li>
                </template>
            </ol>

            <div class="flex items-center gap-3 rounded-xl bg-surface-raised p-3">
                <BaseIcon name="file-spreadsheet" :size="20" class="shrink-0 text-success" />
                <div class="flex min-w-0 flex-1 flex-col gap-0.5">
                    <span class="truncate text-sm font-semibold">{{ preview.file_name }}</span>
                    <span class="text-xs text-text-muted">{{
                        plural(preview.lines, 'users.import.file_meta_one', 'users.import.file_meta_many', {
                            size: preview.size_kb,
                        })
                    }}</span>
                </div>
                <BaseButton variant="secondary" icon="refresh-cw" :loading="reading" @click="pick">{{
                    t('users.import.change_file')
                }}</BaseButton>
            </div>

            <section class="flex flex-col">
                <h3 class="text-[13px] font-semibold">{{ t('users.import.columns') }}</h3>
                <div
                    v-for="column in preview.columns"
                    :key="column.source"
                    class="flex items-center gap-3 border-b border-border py-2"
                >
                    <span class="font-mono text-xs font-medium text-text-muted">{{ column.source }}</span>
                    <BaseIcon name="arrow-right" :size="14" class="shrink-0 text-text-muted" />
                    <span class="flex-1 text-[13px] font-medium">{{ tr(column.field) }}</span>
                    <BaseIcon
                        :name="column.ok ? 'circle-check' : 'circle-alert'"
                        :size="16"
                        class="shrink-0"
                        :class="column.ok ? 'text-success' : 'text-warning'"
                    />
                </div>
            </section>

            <p
                class="flex gap-2.5 rounded-xl p-3 text-xs font-medium"
                :class="preview.ignored.length ? 'bg-warning-soft' : 'bg-surface-raised'"
            >
                <BaseIcon
                    :name="preview.ignored.length ? 'triangle-alert' : 'info'"
                    :size="16"
                    class="shrink-0"
                    :class="preview.ignored.length ? 'text-warning' : 'text-text-muted'"
                />
                <span>{{ summary }}</span>
            </p>

            <BaseRadioGroup
                id="import-mode"
                v-model="form.mode"
                :label="t('users.import.mode')"
                :options="modes"
                hide-label
            />

            <button
                type="button"
                class="self-start text-xs font-semibold text-accent hover:underline"
                @click="downloadTemplate"
            >
                {{ t('users.import.template') }}
            </button>
        </template>

        <template #footer>
            <BaseButton variant="ghost" @click="open = false">{{ t('core.common.cancel') }}</BaseButton>
            <BaseButton type="submit" icon="upload" :disabled="ready === 0 || reading" :loading="form.processing">
                {{ plural(ready, 'users.import.submit_one', 'users.import.submit_many') }}
            </BaseButton>
        </template>
    </FormDialog>
</template>
