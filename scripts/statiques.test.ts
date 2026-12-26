// Tests de `statiques.ts` : `bun test scripts`. couvre: CA-30

import { describe, expect, test } from "bun:test";

import { analyser, parcouru } from "./statiques";

const regles = (source: string, fichier = "x.vue") => analyser(fichier, source).map((v) => v.regle);

describe("refuse une liste écrite en dur", () => {
  test("prop de liste liée à un tableau littéral (Vue et JSX)", () => {
    expect(regles(`<Select :options="['Actif', 'Suspendu']" />`)).toHaveLength(1);
    expect(regles(`<Tabs tabs={[{ label: 'A' }]} />`, "x.tsx")).toHaveLength(1);
  });

  test("v-for sur un tableau littéral", () => {
    expect(regles(`<li v-for="role in ['Admin', 'Membre']">{{ role }}</li>`)).toHaveLength(1);
  });

  test("tableau d'entrées de menu", () => {
    const source = `const nav = [
      { label: 'Utilisateurs', href: '/admin/users' },
      { label: 'Rôles', href: '/admin/roles' },
    ];`;
    expect(regles(source, "menu.ts")[0]).toContain("2 entrées");
  });

  test("libellés parcourus par .map ou rangés dans une variable de liste", () => {
    expect(regles(`{['Brouillons', 'Publiés'].map((s) => <b>{s}</b>)}`, "x.tsx")).toHaveLength(1);
    expect(regles(`const statusOptions = ['draft', 'published'];`, "x.ts")).toHaveLength(1);
  });

  test("option à valeur fixe", () => {
    expect(regles(`<select><option value="draft">Brouillons</option></select>`)).toHaveLength(1);
  });
});

describe("laisse passer le code qui lit le serveur", () => {
  test("listes venues des props", () => {
    const source = `
      <Link v-for="entry in navigation.bar" :key="entry.module" :href="entry.route" />
      <option value="">Tous</option>
      <option v-for="a in authors" :key="a.id" :value="a.id">{{ a.name }}</option>
      <Tabs :tabs="current.tabs" />`;
    expect(regles(source)).toEqual([]);
  });

  test("tableaux techniques et objets de correspondance", () => {
    const source = `
      const [module, ...page] = name.split('/');
      const extensions = ['vue', 'tsx'];
      const byName: Record<string, Component> = { users: Users, newspaper: Newspaper };
      const cta = props.space ? { href: props.space, label: 'Espace' } : { href: '/login', label: 'Connexion' };`;
    expect(regles(source, "x.ts")).toEqual([]);
  });

  test("exception justifiée en commentaire", () => {
    const source = `// statiques: autorisé — tailles d'icônes de la maquette, pas une liste affichée
const sizes = [{ label: 's', value: 16 }, { label: 'm', value: 20 }];`;
    expect(regles(source, "x.ts")).toEqual([]);
  });
});

test("parcourt les composants et les pages, pas les tests ni les déclarations", () => {
  expect(["Page.vue", "page.tsx", "icons.ts"].every(parcouru)).toBe(true);
  expect(["BaseSelect.test.ts", "Vue.test.tsx", "env.d.ts", "README.md"].some(parcouru)).toBe(false);
});
