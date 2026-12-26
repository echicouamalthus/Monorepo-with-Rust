// Composants des écrans de liste (T1-08, maquette Molecules/Organisms) : états, accessibilité,
// aucun texte en dur. `bun run test` dans packages/ui.

import { flushPromises, mount } from '@vue/test-utils';
import { afterEach, describe, expect, it } from 'vite-plus/test';
import type { Component } from 'vue';

import {
    ActionMenu,
    ActionMenuItem,
    ActionMenuSeparator,
    BaseToast,
    Breadcrumb,
    ConfirmDialog,
    EmptyState,
    FileDropzone,
    FilterMultiSelect,
    FormDialog,
    PageHeader,
    PaginationBar,
    RoleTag,
    SaveBar,
    SearchField,
    TableCard,
    TabsBar,
    UserCell,
} from '../src';
import { fieldClasses, stateClasses } from '../src/fields';

afterEach(() => {
    document.body.innerHTML = '';
});

describe('champs (Atoms/Text Input)', () => {
    it('fond surface-raised, bordure border, focus inverse, erreur danger', () => {
        expect(fieldClasses).toContain('bg-surface-raised');
        expect(fieldClasses).toContain('focus:border-inverse');
        expect(stateClasses(false)).toBe('border-border');
        expect(stateClasses(true)).toContain('border-danger');
    });
});

describe('SearchField', () => {
    it('nomme le champ et affiche le raccourci', async () => {
        const wrapper = mount(SearchField, { props: { id: 'q', label: 'Rechercher', shortcut: 'Ctrl K' } });
        const input = wrapper.get('input');
        expect(input.attributes('aria-label')).toBe('Rechercher');
        expect(wrapper.get('kbd').text()).toBe('Ctrl K');
        await input.setValue('nina');
        expect(wrapper.emitted('update:modelValue')?.[0]).toEqual(['nina']);
    });
});

describe('Breadcrumb et PageHeader', () => {
    it('la dernière étape est la page courante, sans lien', () => {
        const wrapper = mount(Breadcrumb, {
            props: { label: 'Fil', items: [{ label: 'Administration', href: '/admin' }, { label: 'Utilisateurs' }] },
        });
        expect(wrapper.findAll('a').map((a) => a.text())).toEqual(['Administration']);
        expect(wrapper.get('[aria-current="page"]').text()).toBe('Utilisateurs');
    });

    it('titre de niveau 1, sous-titre et actions', () => {
        const wrapper = mount(PageHeader, {
            props: { title: 'Utilisateurs', subtitle: '48 comptes' },
            slots: { actions: '<button>Inviter</button>' },
        });
        expect(wrapper.get('h1').text()).toBe('Utilisateurs');
        expect(wrapper.text()).toContain('48 comptes');
        expect(wrapper.get('button').text()).toBe('Inviter');
    });
});

describe('TabsBar', () => {
    it("marque l'onglet actif et affiche le compte", () => {
        const wrapper = mount(TabsBar, {
            props: {
                label: 'Onglets',
                tabs: [
                    { label: 'Utilisateurs', href: '/admin/users', active: true, count: 48 },
                    { label: 'Rôles', href: '/admin/roles', active: false },
                ],
            },
        });
        const active = wrapper.get('[aria-current="page"]');
        expect(active.text()).toBe('Utilisateurs · 48');
        expect(active.classes()).toContain('border-accent');
        expect(wrapper.findAll('a')).toHaveLength(2);
    });
});

describe('UserCell et RoleTag', () => {
    it('affiche le nom, l’email et le suffixe', () => {
        const text = mount(UserCell, {
            props: { name: 'Nina Diallo', email: 'nina@example.com', suffix: 'vous' },
        }).text();
        expect(text).toContain('Nina Diallo');
        expect(text).toContain('nina@example.com');
        expect(text).toContain('vous');
    });

    it('un rôle système porte un cadenas nommé', () => {
        const wrapper = mount(RoleTag, {
            props: { locked: true, lockedLabel: 'Rôle système' },
            slots: { default: 'Admin' },
        });
        expect(wrapper.find('[aria-label="Rôle système"]').exists()).toBe(true);
        expect(wrapper.text()).toBe('Admin');
    });
});

describe('ActionMenu', () => {
    it('le bouton ⋯ est nommé et ouvre les entrées', async () => {
        const wrapper = mount(
            {
                components: { ActionMenu, ActionMenuItem, ActionMenuSeparator },
                template: `<ActionMenu label="Actions"><ActionMenuItem href="/x/edit" icon="pencil">Modifier</ActionMenuItem><ActionMenuSeparator /><ActionMenuItem danger @select="$emit('gone')">Supprimer</ActionMenuItem></ActionMenu>`,
            },
            { attachTo: document.body },
        );
        const trigger = wrapper.get('button[aria-label="Actions"]');
        await trigger.trigger('keydown', { key: 'Enter' });
        await flushPromises();
        const items = [...document.body.querySelectorAll('[role="menuitem"]')];
        expect(items.map((item) => item.textContent?.trim())).toEqual(['Modifier', 'Supprimer']);
        expect(items[0]?.getAttribute('href')).toBe('/x/edit');
        expect(items[1]?.className).toContain('text-danger');
        expect(document.body.querySelectorAll('[role="separator"]')).toHaveLength(1);
        wrapper.unmount();
    });
});

describe('FilterMultiSelect', () => {
    const options = [
        { value: '1', label: 'Administrateur', count: 2 },
        { value: '2', label: 'Comptable', count: 5 },
        { value: '3', label: 'Développeur', count: 0 },
    ];
    const texts = {
        id: 'roles',
        summary: 'Tous les rôles',
        label: 'Filtrer par rôle',
        options,
        searchPlaceholder: 'Rechercher un rôle…',
        clearLabel: 'Effacer',
        applyLabel: 'Appliquer',
        emptyLabel: 'Aucun rôle',
    };

    it("coche, cherche sans accents et applique dans l'ordre des options", async () => {
        const wrapper = mount(FilterMultiSelect, { props: { ...texts, modelValue: [] }, attachTo: document.body });
        expect(wrapper.get('button[aria-label="Filtrer par rôle"]').text()).toBe('Tous les rôles');
        await wrapper.get('button[aria-label="Filtrer par rôle"]').trigger('click');
        await flushPromises();
        const boxes = () => [...document.body.querySelectorAll<HTMLButtonElement>('button[role="checkbox"]')];
        expect(boxes()).toHaveLength(3);
        expect(document.body.textContent).toContain('5');
        boxes()[2]?.click();
        boxes()[0]?.click();
        await flushPromises();
        const apply = [...document.body.querySelectorAll('button')].find((b) => b.textContent?.includes('Appliquer'));
        expect(apply?.textContent?.trim()).toBe('Appliquer · 2');

        const search = document.body.querySelector<HTMLInputElement>('#roles-search');
        search!.value = 'developpeur';
        search!.dispatchEvent(new Event('input'));
        await flushPromises();
        expect(boxes()).toHaveLength(1);
        search!.value = 'zzz';
        search!.dispatchEvent(new Event('input'));
        await flushPromises();
        expect(document.body.textContent).toContain('Aucun rôle');

        apply?.click();
        await flushPromises();
        expect(wrapper.emitted('update:modelValue')?.[0]).toEqual([['1', '3']]);
        wrapper.unmount();
    });

    it("« Effacer » vide le choix et l'applique", async () => {
        const wrapper = mount(FilterMultiSelect, { props: { ...texts, modelValue: ['2'] }, attachTo: document.body });
        await wrapper.get('button[aria-label="Filtrer par rôle"]').trigger('click');
        await flushPromises();
        [...document.body.querySelectorAll('button')].find((b) => b.textContent?.trim() === 'Effacer')?.click();
        await flushPromises();
        expect(wrapper.emitted('update:modelValue')?.[0]).toEqual([[]]);
        wrapper.unmount();
    });
});

describe('PaginationBar', () => {
    const links = [
        { page: 1, url: '/u?page=1', active: true },
        { page: 2, url: '/u?page=2', active: false },
        { page: null, url: null, active: false },
        { page: 5, url: '/u?page=5', active: false },
    ];

    it('page courante en inverse, ellipse, précédent désactivé', () => {
        const wrapper = mount(PaginationBar, {
            props: {
                label: 'Pagination',
                summary: '1–7 sur 48',
                previousLabel: 'Précédente',
                nextLabel: 'Suivante',
                prevUrl: null,
                nextUrl: '/u?page=2',
                links,
            },
        });
        expect(wrapper.text()).toContain('1–7 sur 48');
        expect(wrapper.get('[aria-current="page"]').classes()).toContain('bg-inverse');
        expect(wrapper.find('a[aria-label="Précédente"]').exists()).toBe(false);
        expect(wrapper.get('a[aria-label="Suivante"]').attributes('href')).toBe('/u?page=2');
        expect(wrapper.text()).toContain('…');
    });

    it('une seule page : le rang sans boutons', () => {
        const wrapper = mount(PaginationBar, {
            props: {
                label: 'P',
                summary: '1–3 sur 3',
                previousLabel: 'P',
                nextLabel: 'S',
                prevUrl: null,
                nextUrl: null,
                links: [{ page: 1, url: '/u', active: true }],
            },
        });
        expect(wrapper.findAll('a')).toHaveLength(0);
    });
});

describe('ConfirmDialog', () => {
    it('confirme seulement après la saisie du mot attendu', async () => {
        const wrapper = mount(ConfirmDialog, {
            props: {
                open: true,
                title: 'Supprimer le rôle ?',
                description: 'Irréversible.',
                confirmLabel: 'Supprimer',
                cancelLabel: 'Annuler',
                expected: 'editor',
                expectedLabel: 'Saisissez editor',
            },
            attachTo: document.body,
        });
        await flushPromises();
        const dialog = document.body.querySelector('[role="alertdialog"]')!;
        expect(dialog.textContent).toContain('Supprimer le rôle ?');
        const confirm = [...dialog.querySelectorAll('button')].find((b) => b.textContent?.includes('Supprimer'))!;
        expect(confirm.disabled).toBe(true);
        const input = dialog.querySelector('input')!;
        input.value = 'editor';
        input.dispatchEvent(new Event('input'));
        await flushPromises();
        expect(confirm.disabled).toBe(false);
        confirm.click();
        expect(wrapper.emitted('confirm')).toHaveLength(1);
        wrapper.unmount();
    });

    it('montre le champ du slot et reste bloquée tant que `disabled` (M29 « Désactiver »)', async () => {
        const wrapper = mount(ConfirmDialog, {
            props: {
                open: true,
                title: 'Désactiver 2 comptes ?',
                confirmLabel: 'Désactiver',
                cancelLabel: 'Annuler',
                disabled: true,
            },
            slots: { default: '<label>Motif de départ</label>' },
            attachTo: document.body,
        });
        await flushPromises();
        const dialog = document.body.querySelector('[role="alertdialog"]')!;
        expect(dialog.textContent).toContain('Motif de départ');
        const confirm = [...dialog.querySelectorAll('button')].find((b) => b.textContent?.includes('Désactiver'))!;
        expect(confirm.disabled).toBe(true);
        await wrapper.setProps({ disabled: false } as never);
        expect(confirm.disabled).toBe(false);
        wrapper.unmount();
    });
});

describe('BaseToast et EmptyState', () => {
    it('le toast annonce et se ferme', async () => {
        const wrapper = mount(BaseToast, { props: { title: 'Rôle créé', closeLabel: 'Fermer' } });
        expect(wrapper.get('[role="status"]').text()).toContain('Rôle créé');
        await wrapper.get('button[aria-label="Fermer"]').trigger('click');
        expect(wrapper.emitted('close')).toHaveLength(1);
    });

    it('le toast peut finir sa description par un lien (E22 « Télécharger le rapport »)', async () => {
        const wrapper = mount(BaseToast, {
            props: {
                title: '29 utilisateurs importés',
                description: '3 lignes ignorées.',
                actionLabel: 'Télécharger le rapport.',
                closeLabel: 'Fermer',
            },
        });
        const link = wrapper.findAll('button').find((button) => button.text() === 'Télécharger le rapport.')!;
        await link.trigger('click');
        expect(wrapper.emitted('action')).toHaveLength(1);
    });

    it("l'état vide affiche son action", () => {
        const wrapper = mount(EmptyState, {
            props: { title: 'Aucun résultat', description: 'Essayez autre chose.' },
            slots: { default: '<button>Réinitialiser</button>' },
        });
        expect(wrapper.text()).toContain('Aucun résultat');
        expect(wrapper.get('button').text()).toBe('Réinitialiser');
    });
});

describe('aucun texte en dur (écrans)', () => {
    const cas: [string, Component, Record<string, unknown>][] = [
        ['SearchField', SearchField, { id: 'a', label: '§' }],
        ['Breadcrumb', Breadcrumb, { label: '§', items: [] }],
        ['PageHeader', PageHeader, { title: '§' }],
        ['TabsBar', TabsBar, { label: '§', tabs: [] }],
        ['RoleTag', RoleTag, { locked: true }],
        ['EmptyState', EmptyState, { title: '§' }],
        ['TableCard', TableCard, {}],
        ['BaseToast', BaseToast, { title: '§', closeLabel: '§' }],
        [
            'PaginationBar',
            PaginationBar,
            { label: '§', summary: '§', previousLabel: '§', nextLabel: '§', prevUrl: null, nextUrl: null, links: [] },
        ],
    ];

    it.each(cas)('%s', (_, component, props) => {
        const text = mount(component, { props }).text();
        expect(text.replaceAll('§', '').trim()).toBe('');
    });
});

describe('FileDropzone', () => {
    const labels = {
        id: 'cover',
        label: 'Couverture',
        dropText: 'Glisser ici ou',
        browseLabel: 'parcourir',
        replaceLabel: 'Remplacer',
        removeLabel: 'Supprimer',
        hint: 'PNG, 2 Mo',
    };

    it('vide : zone de dépôt reliée au champ fichier, un dépôt émet le fichier', async () => {
        const wrapper = mount(FileDropzone, { props: labels });
        const input = wrapper.get('input[type="file"]');
        expect(input.attributes('aria-describedby')).toBe('cover-hint');
        expect(wrapper.get('label[for="cover"]').text()).toContain('parcourir');
        const file = new File(['x'], 'logo.png', { type: 'image/png' });
        await wrapper.get('label[for="cover"]').trigger('drop', { dataTransfer: { files: [file] } });
        expect(wrapper.emitted('select')?.[0]).toEqual([file]);
    });

    it('rempli : aperçu, nom, détails, Remplacer et Supprimer', async () => {
        const wrapper = mount(FileDropzone, {
            props: { ...labels, preview: '/x.png', fileName: 'logo.png', fileMeta: 'PNG · 4 Ko' },
        });
        expect(wrapper.find('label[for="cover"]').exists()).toBe(false);
        expect(wrapper.text()).toContain('logo.png');
        expect(wrapper.text()).toContain('PNG · 4 Ko');
        const remove = wrapper.findAll('button').find((b) => b.text() === 'Supprimer')!;
        await remove.trigger('click');
        expect(wrapper.emitted('remove')).toHaveLength(1);
    });

    it("l'erreur est annoncée et reliée au champ", () => {
        const wrapper = mount(FileDropzone, { props: { ...labels, error: 'Trop lourd' } });
        expect(wrapper.get('input').attributes('aria-invalid')).toBe('true');
        expect(wrapper.get('#cover-error').text()).toBe('Trop lourd');
    });

    it('aucun texte en dur', () => {
        const props = { id: 'a', label: '§', dropText: '§', browseLabel: '§', replaceLabel: '§', removeLabel: '§' };
        expect(mount(FileDropzone, { props }).text().replaceAll('§', '').trim()).toBe('');
    });
});

describe('FormDialog', () => {
    it('affiche ses champs, se ferme par son bouton nommé et soumet le formulaire', async () => {
        const wrapper = mount(FormDialog, {
            props: {
                open: true,
                title: 'Suspendre Kofi ?',
                description: 'Il ne pourra plus se connecter.',
                closeLabel: 'Fermer',
            },
            slots: { default: '<input id="motif" />', footer: '<button type="submit">Suspendre</button>' },
            attachTo: document.body,
        });
        await flushPromises();
        const dialog = document.body.querySelector('[role="dialog"]')!;
        expect(dialog.textContent).toContain('Suspendre Kofi ?');
        expect(dialog.querySelector('#motif')).not.toBeNull();
        (dialog.querySelector('button[type="submit"]') as HTMLButtonElement).click();
        await flushPromises();
        expect(wrapper.emitted('submit')).toHaveLength(1);
        (dialog.querySelector('button[aria-label="Fermer"]') as HTMLButtonElement).click();
        await flushPromises();
        expect(wrapper.emitted('update:open')?.at(-1)).toEqual([false]);
    });
});

describe('SaveBar', () => {
    it("n'apparaît qu'après une modification et renvoie ses deux actions", async () => {
        const props = {
            visible: false,
            message: 'Modifications non enregistrées',
            saveLabel: 'Enregistrer',
            cancelLabel: 'Annuler',
        };
        const wrapper = mount(SaveBar, { props });
        expect(wrapper.find('[role="region"]').exists()).toBe(false);
        await wrapper.setProps({ visible: true } as Record<string, unknown>);
        const region = wrapper.get('[role="region"]');
        expect(region.attributes('aria-label')).toBe('Modifications non enregistrées');
        const [cancel, save] = region.findAll('button');
        await cancel!.trigger('click');
        await save!.trigger('click');
        expect(wrapper.emitted('cancel')).toHaveLength(1);
        expect(wrapper.emitted('save')).toHaveLength(1);
    });
});
