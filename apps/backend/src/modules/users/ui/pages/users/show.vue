<script setup lang="ts">
/**
 * `GET /admin/users/{id}` (S21 · Profil) : informations personnelles modifiables en ligne (M28),
 * la barre d'enregistrement apparaît à la première modification ; champs personnalisés (maquette
 * jusqu'à Paramètres › Champs personnalisés : un clic annonce « Bientôt ») ; carte Compte en lecture seule.
 * Aussi `GET /account` (S60 · Mon profil) : seuls prénom, nom, téléphone, langue et fuseau changent.
 */
import { useForm } from '@inertiajs/vue3';
import { computed } from 'vue';

import type { PropsOf, ReferenceOption, UpdateProfile } from '@contracts';
import { BaseInput, BaseSelect, SaveBar } from '@app/ui';

import { choiceOptions, idModel, textChoiceOptions, textModel } from '../../../../core/ui/composables/choices';
import { useSoon } from '../../../../core/ui/composables/useSoon';
import { useLocale, useTranslate } from '../../../../core/ui/composables/useLocale';
import UserFileLayout from '../../components/UserFileLayout.vue';
import { longDate, referenceLabel, shortDate, spacedPhone, timeOf } from '../../file';

const props = defineProps<PropsOf<'users/users/show'>>();

const { t, tr } = useTranslate();
const { locale } = useLocale();
const soon = useSoon();
// Le téléphone s'affiche espacé (« +225 07 08 09 10 11 ») et part sans espaces.
const values = () => ({ ...props.profile, phone: props.profile.phone && spacedPhone(props.profile.phone) });
const form = useForm<UpdateProfile>(values());
const readonly = computed(() => !props.file.can.update);
// Mon profil : l'adresse, le poste, le site et le responsable restent l'affaire d'un administrateur.
const managed = computed(() => readonly.value || props.file.account);

const references = (items: ReferenceOption[]) =>
    choiceOptions(
        t('users.profile.none'),
        items.map((item) => ({ id: Number(item.value), label: referenceLabel(item, locale.value) })),
    );
const jobTitles = computed(() => references(props.options.job_titles));
const sites = computed(() => references(props.options.sites));
const managers = computed(() =>
    choiceOptions(
        t('users.profile.no_manager'),
        props.options.managers.map((manager) => ({ id: Number(manager.value), label: manager.label })),
    ),
);
const locales = computed(() =>
    textChoiceOptions(
        t('users.profile.default_locale'),
        props.options.locales.map((option) => ({ ...option, label: tr(option.label) })),
    ),
);
const timezones = computed(() => textChoiceOptions(t('users.profile.default_timezone'), props.options.timezones));

const jobTitle = idModel(
    () => form.job_title_id,
    (id) => (form.job_title_id = id),
);
const site = idModel(
    () => form.site_id,
    (id) => (form.site_id = id),
);
const manager = idModel(
    () => form.manager_id,
    (id) => (form.manager_id = id),
);
const language = textModel(
    () => form.locale,
    (value) => (form.locale = value),
);
const timezone = textModel(
    () => form.timezone,
    (value) => (form.timezone = value),
);
const phone = computed({
    get: () => form.phone ?? '',
    set: (value: string) => (form.phone = value.trim() ? value : null),
});

function save() {
    form.transform((data) => {
        const phone = data.phone?.replace(/\s/g, '') || null;
        return props.file.account
            ? {
                  first_name: data.first_name,
                  last_name: data.last_name,
                  phone,
                  locale: data.locale,
                  timezone: data.timezone,
              }
            : { ...data, phone };
    }).put(props.file.base_url, {
        preserveScroll: true,
        onSuccess: () => {
            form.defaults(values());
            form.reset();
        },
    });
}

function cancel() {
    form.reset();
    form.clearErrors();
}
</script>

<template>
    <UserFileLayout :file="file">
        <form class="flex flex-col gap-5 rounded-card bg-surface p-6" @submit.prevent="save">
            <div class="flex flex-col gap-1">
                <h2 class="text-xl font-semibold">{{ t('users.profile.title') }}</h2>
                <p class="text-[13px] text-text-muted">
                    {{
                        file.account
                            ? t('users.account_page.card_desc')
                            : readonly
                              ? t('users.profile.readonly')
                              : t('users.profile.subtitle')
                    }}
                </p>
            </div>
            <div class="grid gap-x-4 gap-y-5 md:grid-cols-2">
                <BaseInput
                    id="first_name"
                    v-model="form.first_name"
                    :label="t('users.profile.first_name')"
                    :error="tr(form.errors.first_name)"
                    :readonly="readonly"
                    required
                />
                <BaseInput
                    id="last_name"
                    v-model="form.last_name"
                    :label="t('users.profile.last_name')"
                    :error="tr(form.errors.last_name)"
                    :readonly="readonly"
                    required
                />
                <BaseInput
                    id="email"
                    v-model="form.email"
                    type="email"
                    :label="t('users.profile.email')"
                    :hint="t('users.profile.email_hint')"
                    :error="tr(form.errors.email)"
                    :readonly="managed"
                    required
                />
                <BaseInput
                    id="phone"
                    v-model="phone"
                    type="tel"
                    autocomplete="tel"
                    :label="t('users.profile.phone')"
                    :placeholder="t('users.profile.phone_placeholder')"
                    :hint="t('users.profile.phone_hint')"
                    :error="tr(form.errors.phone)"
                    :readonly="readonly"
                />
                <BaseSelect
                    id="job_title"
                    v-model="jobTitle"
                    :options="jobTitles"
                    :label="t('users.profile.job_title')"
                    :hint="t('users.profile.job_title_hint')"
                    :error="tr(form.errors.job_title_id)"
                    :disabled="managed"
                />
                <BaseSelect
                    id="manager"
                    v-model="manager"
                    :options="managers"
                    :label="t('users.profile.manager')"
                    :error="tr(form.errors.manager_id)"
                    :disabled="managed"
                />
                <BaseSelect
                    id="locale"
                    v-model="language"
                    :options="locales"
                    :label="t('users.profile.locale')"
                    :error="tr(form.errors.locale)"
                    :disabled="readonly"
                />
                <BaseSelect
                    id="timezone"
                    v-model="timezone"
                    :options="timezones"
                    :label="t('users.profile.timezone')"
                    :error="tr(form.errors.timezone)"
                    :disabled="readonly"
                />
                <BaseSelect
                    id="site"
                    v-model="site"
                    :options="sites"
                    :label="t('users.profile.site')"
                    :hint="t('users.profile.site_hint')"
                    :error="tr(form.errors.site_id)"
                    :disabled="managed"
                />
            </div>
        </form>

        <section class="flex flex-col gap-5 rounded-card bg-surface p-6">
            <div class="flex flex-col gap-1">
                <h2 class="text-xl font-semibold">{{ t('users.custom_fields.title') }}</h2>
                <p class="text-[13px] text-text-muted">{{ t('users.custom_fields.subtitle') }}</p>
            </div>
            <div class="grid gap-x-4 gap-y-5 md:grid-cols-2" @click="soon">
                <BaseInput
                    id="employee_number"
                    :model-value="custom_fields.employee_number"
                    :label="t('users.custom_fields.employee_number')"
                    readonly
                    required
                />
                <BaseInput
                    id="hired_on"
                    :model-value="shortDate(custom_fields.hired_on, locale)"
                    :label="t('users.custom_fields.hired_on')"
                    readonly
                    required
                />
                <BaseInput
                    id="emergency_contact"
                    :model-value="custom_fields.emergency_contact ?? ''"
                    :label="t('users.custom_fields.emergency_contact')"
                    :hint="t('users.custom_fields.emergency_contact_hint')"
                    readonly
                    required
                />
            </div>
        </section>

        <section class="flex flex-col gap-4 rounded-card bg-surface p-6">
            <div class="flex flex-col gap-1">
                <h2 class="text-xl font-semibold">{{ t('users.account.title') }}</h2>
                <p class="text-[13px] text-text-muted">{{ t('users.account.subtitle') }}</p>
            </div>
            <dl class="flex flex-col text-[13px]">
                <div class="grid grid-cols-[200px_1fr] gap-4 border-b border-border py-3">
                    <dt class="text-text-muted">{{ t('users.account.internal_id') }}</dt>
                    <dd>{{ account.internal_id }}</dd>
                </div>
                <div class="grid grid-cols-[200px_1fr] gap-4 border-b border-border py-3">
                    <dt class="text-text-muted">{{ t('users.account.created_at') }}</dt>
                    <dd>
                        {{
                            account.created_by
                                ? t('users.account.created_by', {
                                      date: longDate(account.created_at, locale),
                                      name: account.created_by,
                                  })
                                : file.account && !account.invited
                                  ? t('users.account_page.installation', { date: longDate(account.created_at, locale) })
                                  : longDate(account.created_at, locale)
                        }}
                    </dd>
                </div>
                <div
                    v-if="account.invitation_accepted_at || file.account"
                    class="grid grid-cols-[200px_1fr] gap-4 border-b border-border py-3"
                >
                    <dt class="text-text-muted">{{ t('users.account.invitation_accepted') }}</dt>
                    <dd>
                        {{
                            account.invitation_accepted_at
                                ? t('users.account.date_at', {
                                      date: longDate(account.invitation_accepted_at, locale),
                                      time: timeOf(account.invitation_accepted_at, locale),
                                  })
                                : '—'
                        }}
                    </dd>
                </div>
                <div class="grid grid-cols-[200px_1fr] gap-4 py-3">
                    <dt class="text-text-muted">{{ t('users.account.login_method') }}</dt>
                    <dd>{{ tr(account.login_method) }}</dd>
                </div>
            </dl>
        </section>

        <SaveBar
            :visible="form.isDirty && !readonly"
            :message="t('users.profile.unsaved')"
            :save-label="t('core.common.save')"
            :cancel-label="t('core.common.cancel')"
            :processing="form.processing"
            @save="save"
            @cancel="cancel"
        />
    </UserFileLayout>
</template>
