// Composants de base (docs/04 §4, §7) : états, accessibilité, aucun texte en dur. `bun run test` dans packages/ui.

import { flushPromises, mount } from '@vue/test-utils';
import { afterEach, describe, expect, it, vi } from 'vite-plus/test';
import { h, nextTick, ref, type Component } from 'vue';

import {
    BaseAvatar,
    BaseBadge,
    BaseButton,
    BaseCheckbox,
    BaseIconButton,
    BaseInput,
    BaseRadioGroup,
    BaseSelect,
    BaseSvg,
    BaseSwitch,
    BaseTextarea,
    BaseTooltip,
    ChipInput,
    CommandPalette,
    KpiCard,
    LanguageSwitch,
    OtpInput,
    PermissionState,
    SettingRow,
    SkeletonKpi,
    SkeletonRow,
    StatusPanel,
    ViewSwitch,
} from '../src';

const roles = [
    { value: 'admin', label: 'Administrateur' },
    { value: 'member', label: 'Membre' },
];
const views = [
    { value: 'grid', label: 'Grille', icon: 'layout-grid' },
    { value: 'list', label: 'Liste', icon: 'scroll-text' },
];

afterEach(() => {
    document.body.innerHTML = '';
});

describe('BaseButton', () => {
    it('est un bouton primaire par défaut', () => {
        const button = mount(BaseButton, { slots: { default: 'Enregistrer' } }).get('button');
        expect(button.attributes('type')).toBe('button');
        expect(button.classes()).toContain('bg-accent-strong');
    });

    it('chargement : occupé, désactivé, avec indicateur', () => {
        const wrapper = mount(BaseButton, { props: { loading: true }, slots: { default: 'Enregistrer' } });
        const button = wrapper.get('button');
        expect(button.attributes('aria-busy')).toBe('true');
        expect(button.attributes('disabled')).toBeDefined();
        expect(wrapper.find('[data-testid="spinner"]').exists()).toBe(true);
    });

    it('avec href, c’est un lien', () => {
        const link = mount(BaseButton, { props: { href: '/admin/users' }, slots: { default: 'Voir' } }).get('a');
        expect(link.attributes('href')).toBe('/admin/users');
    });

    it('danger', () => {
        const button = mount(BaseButton, { props: { variant: 'danger' }, slots: { default: 'Supprimer' } }).get(
            'button',
        );
        expect(button.classes()).toContain('bg-danger');
    });
});

describe('BaseIconButton et BaseTooltip', () => {
    it('le libellé est le nom accessible', () => {
        const button = mount(BaseIconButton, { props: { icon: 'users', label: 'Utilisateurs' } }).get('button');
        expect(button.attributes('aria-label')).toBe('Utilisateurs');
        expect(button.text()).toBe('');
    });

    it('un clic arrive jusqu’au bouton, malgré l’infobulle autour', async () => {
        const onClick = vi.fn();
        const button = mount(BaseIconButton, { props: { icon: 'x', label: 'Retirer' }, attrs: { onClick } }).get(
            'button',
        );
        await button.trigger('click');
        expect(onClick).toHaveBeenCalledTimes(1);
    });

    it('l’infobulle s’ouvre au focus clavier', async () => {
        const wrapper = mount(BaseTooltip, {
            props: { label: 'Rôles et permissions' },
            slots: { default: '<button type="button">x</button>' },
            attachTo: document.body,
        });
        await wrapper.get('button').trigger('focus');
        await flushPromises();
        expect(document.body.querySelector('[role="tooltip"]')?.textContent).toContain('Rôles et permissions');
        wrapper.unmount();
    });
});

describe('champs', () => {
    it('BaseInput relie libellé, valeur et erreur', async () => {
        const wrapper = mount(BaseInput, {
            props: { id: 'email', label: 'Adresse e-mail', error: 'Adresse invalide', modelValue: 'contact@' },
        });
        const input = wrapper.get('input');
        expect(wrapper.get('label').attributes('for')).toBe('email');
        expect(input.attributes('aria-invalid')).toBe('true');
        expect(input.attributes('aria-describedby')).toBe('email-error');
        expect(wrapper.get('#email-error').text()).toBe('Adresse invalide');

        await input.setValue('contact@mz.ci');
        expect(wrapper.emitted('update:modelValue')?.at(-1)).toEqual(['contact@mz.ci']);
    });

    it('BaseInput : aide, désactivé, lecture seule', () => {
        const wrapper = mount(BaseInput, {
            props: { id: 'org', hint: 'Visible par tous', disabled: true, readonly: true },
        });
        const input = wrapper.get('input');
        expect(input.attributes('aria-describedby')).toBe('org-hint');
        expect(input.attributes('aria-invalid')).toBeUndefined();
        expect(input.attributes('disabled')).toBeDefined();
        expect(input.attributes('readonly')).toBeDefined();
    });

    it('BaseTextarea', () => {
        const wrapper = mount(BaseTextarea, { props: { id: 'bio', label: 'Description', error: 'Trop long' } });
        expect(wrapper.get('textarea').attributes('aria-describedby')).toBe('bio-error');
    });

    it('BaseSelect affiche les options reçues et signale l’erreur', async () => {
        const wrapper = mount(BaseSelect, {
            props: { id: 'role', label: 'Rôle', options: roles, placeholder: 'Choisir', error: 'Obligatoire' },
            attachTo: document.body,
        });
        const trigger = wrapper.get('#role');
        expect(trigger.attributes('aria-invalid')).toBe('true');
        expect(trigger.text()).toContain('Choisir');

        await trigger.trigger('keydown', { key: 'Enter' });
        await flushPromises();
        const items = [...document.body.querySelectorAll('[role="option"]')].map((item) => item.textContent?.trim());
        expect(items).toEqual(['Administrateur', 'Membre']);
        wrapper.unmount();
    });

    it('BaseSelect suit le libellé de l’option choisie quand les options changent (langue)', async () => {
        const options = ref([{ value: 'all', label: 'Tous les statuts' }]);
        const wrapper = mount(() => h(BaseSelect, { id: 'statut', options: options.value, modelValue: 'all' }));
        expect(wrapper.get('#statut').text()).toContain('Tous les statuts');
        options.value = [{ value: 'all', label: 'All statuses' }];
        await nextTick();
        expect(wrapper.get('#statut').text()).toContain('All statuses');
    });

    it('BaseSelect reprend l’icône et la teinte de l’option choisie (portée « Tout »)', async () => {
        const scopes = [
            { value: 'team', label: 'Son équipe', icon: 'users' },
            { value: 'all', label: 'Tout', icon: 'globe', tone: 'accent' as const },
        ];
        const wrapper = mount(() => h(BaseSelect, { id: 'scope', options: scopes, modelValue: 'all' }));
        const trigger = wrapper.get('#scope');
        expect(trigger.classes()).toContain('bg-accent-soft!');
        expect(trigger.find('svg.text-accent-text').exists()).toBe(true);
        const team = mount(() => h(BaseSelect, { id: 'scope-team', options: scopes, modelValue: 'team' }));
        expect(team.get('#scope-team').classes()).not.toContain('bg-accent-soft!');
        expect(team.get('#scope-team').find('svg').exists()).toBe(true);
    });

    it('sans libellé visible, ariaLabel nomme le contrôle (recherche, filtre)', () => {
        const input = mount(BaseInput, { props: { id: 'q', ariaLabel: 'Rechercher' } });
        expect(input.get('input').attributes('aria-label')).toBe('Rechercher');
        const select = mount(BaseSelect, { props: { id: 'status', options: roles, ariaLabel: 'Statut' } });
        expect(select.get('#status').attributes('aria-label')).toBe('Statut');
    });
});

describe('cases et interrupteurs', () => {
    it('BaseCheckbox coche, puis montre l’état indéterminé', async () => {
        const wrapper = mount(BaseCheckbox, { props: { label: 'Exporter', modelValue: false } });
        const box = wrapper.get('[role="checkbox"]');
        expect(box.attributes('aria-checked')).toBe('false');
        await box.trigger('click');
        expect(wrapper.emitted('update:modelValue')?.at(-1)).toEqual([true]);

        const mixed = mount(BaseCheckbox, { props: { label: 'Exporter', modelValue: 'indeterminate' } });
        expect(mixed.get('[role="checkbox"]').attributes('aria-checked')).toBe('mixed');
    });

    it('BaseSwitch est un interrupteur nommé', async () => {
        const wrapper = mount(BaseSwitch, { props: { label: 'Thème sombre', modelValue: false } });
        const toggle = wrapper.get('[role="switch"]');
        expect(toggle.attributes('aria-label')).toBe('Thème sombre');
        await toggle.trigger('click');
        expect(wrapper.emitted('update:modelValue')?.at(-1)).toEqual([true]);
    });

    it('BaseRadioGroup : un groupe nommé, une option par entrée reçue', async () => {
        const wrapper = mount(BaseRadioGroup, { props: { id: 'portee', label: 'Portée', options: roles } });
        const group = wrapper.get('[role="radiogroup"]');
        expect(group.attributes('aria-labelledby')).toBe('portee-label');
        const radios = wrapper.findAll('[role="radio"]');
        expect(radios).toHaveLength(2);
        await radios[1]!.trigger('click');
        expect(wrapper.emitted('update:modelValue')?.at(-1)).toEqual(['member']);
    });

    it("BaseRadioGroup : libellé réservé aux lecteurs d'écran, options en cartes", () => {
        const options = [{ value: '1', label: 'Support', description: 'Tickets clients' }];
        const wrapper = mount(BaseRadioGroup, {
            props: { id: 'role', label: 'Rôle', options, hideLabel: true, cards: true, modelValue: '1' },
        });
        expect(wrapper.get('#role-label').classes()).toContain('sr-only');
        expect(wrapper.get('label').classes()).toContain('rounded-xl');
    });

    it('BaseRadioGroup : une option peut porter une explication sous son libellé', () => {
        const options = [{ value: 'invite', label: 'Inviter', description: 'Lien valable 7 jours' }];
        const wrapper = mount(BaseRadioGroup, { props: { id: 'mode', label: 'Mode', options } });
        expect(wrapper.text()).toContain('Inviter');
        expect(wrapper.text()).toContain('Lien valable 7 jours');
    });
});

describe('ChipInput', () => {
    const mountChips = (modelValue: string[] = []) => {
        const values = ref(modelValue);
        const wrapper = mount(ChipInput, {
            props: {
                id: 'emails',
                label: 'Emails',
                removeLabel: 'Retirer',
                modelValue: values.value,
                'onUpdate:modelValue': (value: string[]) => {
                    values.value = value;
                    void wrapper.setProps({ modelValue: value } as Record<string, unknown>);
                },
            },
        });
        return { wrapper, values };
    };

    it('Entrée et le collage de plusieurs adresses créent des étiquettes, sans doublon', async () => {
        const { wrapper, values } = mountChips();
        const input = wrapper.get('input');
        await input.setValue('a@mz.ci');
        await input.trigger('keydown', { key: 'Enter' });
        expect(values.value).toEqual(['a@mz.ci']);
        await input.setValue('b@mz.ci, a@mz.ci; c@mz.ci ');
        await nextTick();
        expect(values.value).toEqual(['a@mz.ci', 'b@mz.ci', 'c@mz.ci']);
    });

    it('le bouton ✕ nommé retire une étiquette, Retour arrière la dernière', async () => {
        const { wrapper, values } = mountChips(['a@mz.ci', 'b@mz.ci']);
        await wrapper.get('button[aria-label="Retirer a@mz.ci"]').trigger('click');
        expect(values.value).toEqual(['b@mz.ci']);
        await wrapper.get('input').trigger('keydown', { key: 'Backspace' });
        expect(values.value).toEqual([]);
    });

    it('une valeur signalée passe en rouge', () => {
        const wrapper = mount(ChipInput, {
            props: { id: 'e', removeLabel: 'Retirer', modelValue: ['x'], flagged: (value: string) => value === 'x' },
        });
        expect(wrapper.get('span.rounded-pill').classes()).toContain('text-danger');
    });

    it('replie au-delà de collapseAfter en « +N autre », un clic déplie', async () => {
        const wrapper = mount(ChipInput, {
            props: {
                id: 'e',
                removeLabel: 'Retirer',
                modelValue: ['a@mz.ci', 'b@mz.ci', 'c@mz.ci'],
                collapseAfter: 2,
                moreLabel: (count: number) => `+${count} autre`,
                'onUpdate:expanded': (value: boolean) =>
                    wrapper.setProps({ expanded: value } as Record<string, unknown>),
            },
        });
        expect(wrapper.findAll('button[aria-label^="Retirer"]')).toHaveLength(2);
        const more = wrapper.findAll('button').find((button) => button.text() === '+1 autre');
        await more?.trigger('click');
        await nextTick();
        expect(wrapper.findAll('button[aria-label^="Retirer"]')).toHaveLength(3);
    });

    it('sans saisie libre, « Ajouter… » ouvre les choix et ajoute la valeur', async () => {
        const values = ref<string[]>([]);
        const wrapper = mount(ChipInput, {
            props: {
                id: 'roles',
                removeLabel: 'Retirer',
                editable: false,
                addLabel: 'Ajouter…',
                choices: [{ value: '3', label: 'Comptable' }],
                modelValue: values.value,
                'onUpdate:modelValue': (value: string[]) => (values.value = value),
            },
            attachTo: document.body,
        });
        const trigger = wrapper.get('button#roles');
        expect(trigger.text()).toBe('Ajouter…');
        await trigger.trigger('keydown', { key: 'Enter' });
        await flushPromises();
        const item = document.body.querySelector<HTMLElement>('[role="menuitem"]');
        expect(item?.textContent?.trim()).toBe('Comptable');
        item?.click();
        await flushPromises();
        expect(values.value).toEqual(['3']);
        wrapper.unmount();
    });
});

describe('BaseInput : indicatif', () => {
    it('affiche la pastille devant la saisie', () => {
        const wrapper = mount(BaseInput, { props: { id: 'tel', ariaLabel: 'Téléphone', prefix: '+225' } });
        expect(wrapper.text()).toContain('+225');
        expect(wrapper.get('input').classes()).toContain('pl-[62px]');
    });

    it('BaseCheckbox : une ligne d’aide sous le libellé', () => {
        const wrapper = mount(BaseCheckbox, { props: { label: 'Réinitialiser', description: 'Téléphone perdu' } });
        expect(wrapper.text()).toContain('Réinitialiser');
        expect(wrapper.text()).toContain('Téléphone perdu');
    });

    it('marque un champ obligatoire d’un astérisque', () => {
        const wrapper = mount(BaseInput, { props: { id: 'nom', label: 'Nom', required: true } });
        expect(wrapper.get('label').text()).toBe('Nom*');
        expect(wrapper.get('input').attributes('required')).toBeDefined();
    });
});

describe('affichage', () => {
    it('BaseBadge : la couleur double toujours un libellé', () => {
        const wrapper = mount(BaseBadge, { props: { variant: 'success', dot: true }, slots: { default: 'Actif' } });
        expect(wrapper.text()).toBe('Actif');
        expect(wrapper.classes()).toEqual(expect.arrayContaining(['bg-success-soft', 'text-success']));
    });

    it('BaseAvatar : initiales et nom accessible', () => {
        const wrapper = mount(BaseAvatar, { props: { name: 'Awa Mensah' } });
        expect(wrapper.text()).toBe('AM');
        expect(wrapper.get('[role="img"]').attributes('aria-label')).toBe('Awa Mensah');
    });

    it('SettingRow donne au contrôle l’id de son libellé', () => {
        const wrapper = mount(SettingRow, {
            props: { id: 'theme', label: 'Thème sombre', hint: 'Pour tous les écrans' },
            slots: {
                default: '<template #default="{ labelId, hintId }"><i :data-l="labelId" :data-h="hintId" /></template>',
            },
        });
        expect(wrapper.get('i').attributes()).toMatchObject({ 'data-l': 'theme-label', 'data-h': 'theme-hint' });
    });

    it('StatusPanel montre le code, le titre, l’explication et ses actions', () => {
        const panel = mount(StatusPanel, {
            props: { icon: 'lock-keyhole', code: 'Erreur 403', title: 'Accès refusé', description: 'Pourquoi.' },
            slots: { default: () => h('button', 'Retour') },
        });
        expect(panel.get('h1').text()).toBe('Accès refusé');
        expect(panel.text()).toContain('Erreur 403');
        expect(panel.text()).toContain('Pourquoi.');
        expect(panel.get('button').text()).toBe('Retour');
        expect(panel.find('svg').exists()).toBe(true);
    });

    it('SkeletonRow et SkeletonKpi sont décoratifs', () => {
        const row = mount(SkeletonRow, { props: { columns: 3, selectable: true } }).get('[data-skeleton]');
        expect(row.attributes('aria-hidden')).toBe('true');
        // case, pastille, bloc de deux lignes (2), puis les 3 cellules
        expect(row.findAll('span')).toHaveLength(8);
        expect(mount(SkeletonRow).findAll('span')).toHaveLength(8);
        expect(mount(SkeletonKpi).get('[data-skeleton]').attributes('aria-hidden')).toBe('true');
    });

    it('ViewSwitch garde toujours une vue choisie', async () => {
        const wrapper = mount(ViewSwitch, { props: { label: 'Affichage', options: views, modelValue: 'grid' } });
        const items = wrapper.findAll('button');
        expect(items.map((item) => item.attributes('aria-label'))).toEqual(['Grille', 'Liste']);
        await items[0]!.trigger('click');
        expect(wrapper.emitted('update:modelValue')).toBeUndefined();
        await items[1]!.trigger('click');
        expect(wrapper.emitted('update:modelValue')?.at(-1)).toEqual(['list']);
    });

    it('LanguageSwitch : les langues reçues, une toujours choisie', async () => {
        const langues = [
            { value: 'fr', label: 'FR' },
            { value: 'en', label: 'EN' },
        ];
        const wrapper = mount(LanguageSwitch, { props: { label: 'Langue', options: langues, modelValue: 'fr' } });
        const items = wrapper.findAll('button');
        expect(items.map((item) => [item.text(), item.attributes('lang')])).toEqual([
            ['FR', 'fr'],
            ['EN', 'en'],
        ]);
        await items[0]!.trigger('click');
        expect(wrapper.emitted('update:modelValue')).toBeUndefined();
        await items[1]!.trigger('click');
        expect(wrapper.emitted('update:modelValue')?.at(-1)).toEqual(['en']);
    });

    it('KpiCard mène à sa liste détaillée', () => {
        const link = mount(KpiCard, {
            props: { title: 'Tâches actives', value: '42', trend: '+6', href: '/admin/users', accent: true },
        }).get('a');
        expect(link.attributes('href')).toBe('/admin/users');
        expect(link.classes()).toContain('bg-accent-strong');
    });
});

// Règle de 04 §4 : un composant de base n'écrit aucun texte. Tout ce qui s'affiche vient des props.
describe('aucun texte en dur', () => {
    const cas: [string, Component, Record<string, unknown>][] = [
        ['BaseButton', BaseButton, { loading: true }],
        ['BaseIconButton', BaseIconButton, { icon: 'users', label: '§' }],
        ['BaseInput', BaseInput, { id: 'a', error: '§' }],
        ['BaseTextarea', BaseTextarea, { id: 'a' }],
        ['BaseSelect', BaseSelect, { id: 'a', options: [] }],
        ['BaseCheckbox', BaseCheckbox, { modelValue: true }],
        ['BaseSwitch', BaseSwitch, { label: '§' }],
        ['BaseRadioGroup', BaseRadioGroup, { id: 'a', label: '§', options: [] }],
        ['ChipInput', ChipInput, { id: 'a', label: '§', removeLabel: '§', modelValue: ['§'] }],
        ['BaseBadge', BaseBadge, { dot: true }],
        ['SettingRow', SettingRow, { id: 'a', label: '§' }],
        ['SkeletonRow', SkeletonRow, {}],
        ['ViewSwitch', ViewSwitch, { label: '§', options: [], modelValue: 'grid' }],
        ['KpiCard', KpiCard, { title: '§', value: '§', href: '/' }],
        ['LanguageSwitch', LanguageSwitch, { label: '§', options: [], modelValue: 'fr' }],
    ];

    it.each(cas)('%s', (_, component, props) => {
        const text = mount(component, { props }).text();
        expect(text.replaceAll('§', '').trim()).toBe('');
    });
});

describe('BaseInput : afficher le mot de passe', () => {
    it('bascule entre masqué et affiché, et se masque à l’envoi du formulaire', async () => {
        const Form = {
            render: () =>
                h('form', { onSubmit: (event: Event) => event.preventDefault() }, [
                    h(BaseInput, {
                        id: 'pw',
                        label: 'Mot de passe',
                        type: 'password',
                        revealLabel: 'Afficher le mot de passe',
                        concealLabel: 'Masquer le mot de passe',
                    }),
                ]),
        };
        const wrapper = mount(Form, { attachTo: document.body });
        const input = wrapper.get('input');
        expect(input.attributes('type')).toBe('password');
        const toggle = wrapper.get('button[aria-label="Afficher le mot de passe"]');
        expect(toggle.attributes('aria-pressed')).toBe('false');
        await toggle.trigger('click');
        expect(input.attributes('type')).toBe('text');
        expect(wrapper.get('button[aria-label="Masquer le mot de passe"]').attributes('aria-pressed')).toBe('true');
        await wrapper.get('form').trigger('submit');
        expect(input.attributes('type')).toBe('password');
        wrapper.unmount();
    });

    it('sans libellés, aucun bouton : le champ reste masqué', () => {
        const wrapper = mount(BaseInput, { props: { id: 'pw', label: 'Mot de passe', type: 'password' } });
        expect(wrapper.find('button').exists()).toBe(false);
    });
});

describe('CommandPalette', () => {
    const groups = [
        {
            key: 'actions',
            label: 'Actions',
            items: [{ id: 'a1', label: 'Inviter des utilisateurs', hint: 'Action', icon: 'user-plus' }],
        },
        { key: 'pages', label: 'Pages', items: [{ id: 'p1', label: 'Utilisateurs', icon: 'users' }] },
    ];

    it('choisit au clavier et émet le résultat', async () => {
        const wrapper = mount(CommandPalette, {
            props: {
                open: true,
                groups,
                label: 'Recherche',
                closeHint: 'Échap',
                hints: ['↑↓ naviguer'],
                emptyLabel: 'Aucun résultat',
            },
            attachTo: document.body,
        });
        await flushPromises();
        const input = document.body.querySelector<HTMLInputElement>('input[role="combobox"]')!;
        expect(document.body.textContent).toContain('Actions');
        input.dispatchEvent(new KeyboardEvent('keydown', { key: 'ArrowDown', bubbles: true }));
        await nextTick();
        input.dispatchEvent(new KeyboardEvent('keydown', { key: 'Enter', bubbles: true }));
        await nextTick();
        expect(wrapper.emitted('select')?.[0]?.[0]).toMatchObject({ id: 'p1' });
        wrapper.unmount();
    });

    it('annonce l’absence de résultat', async () => {
        const wrapper = mount(CommandPalette, {
            props: {
                open: true,
                groups: [],
                label: 'Recherche',
                closeHint: 'Échap',
                hints: [],
                emptyLabel: 'Aucun résultat',
            },
            attachTo: document.body,
        });
        await flushPromises();
        expect(document.body.textContent).toContain('Aucun résultat');
        wrapper.unmount();
    });
});

describe('PermissionState', () => {
    it('affiche chaque état sans être cliquable, avec son libellé lu', () => {
        for (const state of ['granted', 'partial', 'denied', 'none'] as const) {
            const wrapper = mount(PermissionState, { props: { state, label: `État ${state}` } });
            const mark = wrapper.get('[role="img"]');
            expect(mark.attributes('aria-label')).toBe(`État ${state}`);
            expect(wrapper.find('button, input').exists()).toBe(false);
            expect(wrapper.find('svg').exists()).toBe(state === 'granted');
            wrapper.unmount();
        }
    });
});

describe('OtpInput', () => {
    it('nomme chaque case et remplit tout au collage', async () => {
        const onComplete = vi.fn();
        const wrapper = mount(OtpInput, {
            props: {
                id: 'code',
                label: 'Code à 6 chiffres',
                digitLabel: 'Chiffre {n} sur 6',
                modelValue: '',
                'onUpdate:modelValue': (value: string) => wrapper.setProps({ modelValue: value }),
                onComplete,
            },
        });
        const boxes = wrapper.findAll('input');
        expect(boxes).toHaveLength(6);
        expect(wrapper.get('[role="group"]').attributes('aria-label')).toBe('Code à 6 chiffres');
        expect(boxes[2]!.attributes('aria-label')).toBe('Chiffre 3 sur 6');
        expect(boxes[0]!.attributes('autocomplete')).toBe('one-time-code');

        await boxes[0]!.trigger('paste', { clipboardData: { getData: () => '482 913' } });
        expect(wrapper.props('modelValue')).toBe('482913');
        expect(onComplete).toHaveBeenCalledWith('482913');
    });

    it('ignore les lettres et signale une erreur', async () => {
        const wrapper = mount(OtpInput, {
            props: { id: 'code', label: 'Code', digitLabel: 'Chiffre {n}', modelValue: '', error: 'Code invalide' },
        });
        const first = wrapper.findAll('input')[0]!;
        first.element.value = 'a';
        await first.trigger('input');
        expect(wrapper.emitted('update:modelValue')).toBeUndefined();
        expect(first.attributes('aria-invalid')).toBe('true');
        expect(wrapper.get('[role="alert"]').text()).toBe('Code invalide');
    });
});

describe('BaseSvg', () => {
    it('affiche le dessin donné, caché aux lecteurs d’écran, à la taille demandée', () => {
        const wrapper = mount(BaseSvg, { props: { svg: '<svg viewBox="0 0 24 24"><path d="M5 21h14"/></svg>', size: 18 } });
        expect(wrapper.find('path').attributes('d')).toBe('M5 21h14');
        expect(wrapper.attributes('aria-hidden')).toBe('true');
        expect(wrapper.attributes('style')).toContain('width: 18px');
    });
});
