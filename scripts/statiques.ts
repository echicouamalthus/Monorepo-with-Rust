// Contrôle « Aucun élément statique » (D-105, NFR-11, CA-30).
//
// Usage : bun scripts/statiques.ts
//   Parcourt les composants du front web (apps/backend : src/modules/*/ui, resources/js ; les
//   composants de base de packages/ui) et du mobile (apps/mobile, quand il existera) et refuse
//   toute liste d'options, d'entrées de menu ou d'onglets écrite en dur. Ces listes viennent du serveur : props Inertia (`navigation`,
//   référentiels) ou API, filtrées par droits.
//
// Ce qui est refusé :
//   1. une prop de liste liée à un tableau littéral : `:options="[…]"`, `items={[…]}`, `tabs`… ;
//   2. un `v-for` sur un tableau littéral : `v-for="x in ['a', 'b']"` ;
//   3. un tableau littéral d'au moins deux objets qui ressemblent à des entrées
//      (clés `label`, `href`, `route`, `title`, `value`, `icon`…) ;
//   4. un tableau littéral de chaînes parcouru par `.map(`, ou rangé dans une variable au nom
//      de liste (`options = ['a', 'b']`) ;
//   5. une `<option>` à valeur fixe non vide (`<option value="draft">`) : l'option vide d'un
//      filtre (« Tous », « Aucune ») reste permise.
//
// Exception ponctuelle, justifiée : un commentaire `statiques: autorisé — <raison>` sur la ligne
// ou la ligne au-dessus. Les tests (`*.test.ts`) ne sont pas parcourus : leurs données ne sont
// pas affichées. Le `.tsx` reste parcouru pour l'application mobile (React Native).

import { existsSync, readdirSync, readFileSync, statSync } from "node:fs";
import { join, relative, sep } from "node:path";

const racine = join(import.meta.dir, "..");

/** Dossiers parcourus, relatifs à la racine du monorepo. */
const DOSSIERS = ["apps/backend/resources/js", "apps/backend/src/modules", "packages/ui/src", "apps/mobile"];
const EXTENSIONS = [".vue", ".tsx", ".ts"];
const IGNORES = new Set(["node_modules", "dist", "build", ".expo", "android", "ios"]);

/** Noms de props et de variables qui portent une liste affichée. */
const NOMS_DE_LISTE = "options|items|tabs|links|entries|choices|menu|menuItems|navItems|steps|filters";
/** Clés qui font d'un objet une entrée de liste, de menu ou d'onglets. */
const CLES_D_ENTREE = new Set(["label", "href", "route", "title", "value", "icon", "text", "to"]);

export type Violation = { fichier: string; ligne: number; regle: string; extrait: string };

function ligneDe(source: string, index: number): number {
  return source.slice(0, index).split("\n").length;
}

/** Le texte entre le `[` à `debut` et son `]`, en sautant chaînes et commentaires. */
function tableauA(source: string, debut: number): string | null {
  let profondeur = 0;
  for (let i = debut; i < source.length; i++) {
    const c = source[i];
    if (c === '"' || c === "'" || c === "`") {
      const fin = source.indexOf(c, i + 1);
      if (fin < 0) return null;
      i = fin;
    } else if (c === "/" && source[i + 1] === "/") {
      i = source.indexOf("\n", i);
      if (i < 0) return null;
    } else if (c === "[" || c === "{" || c === "(") {
      profondeur++;
    } else if (c === "]" || c === "}" || c === ")") {
      profondeur--;
      if (profondeur === 0) return c === "]" ? source.slice(debut, i + 1) : null;
    }
  }
  return null;
}

/** Les objets de premier niveau d'un tableau littéral, et leurs clés. */
function objetsDe(tableau: string): Set<string>[] {
  const objets: Set<string>[] = [];
  let profondeur = 0;
  let courant: Set<string> | null = null;
  for (let i = 0; i < tableau.length; i++) {
    const c = tableau[i];
    if (c === '"' || c === "'" || c === "`") {
      const fin = tableau.indexOf(c, i + 1);
      if (fin < 0) break;
      i = fin;
      continue;
    }
    if (c === "[" || c === "{" || c === "(") {
      profondeur++;
      if (c === "{" && profondeur === 2) courant = new Set();
    } else if (c === "]" || c === "}" || c === ")") {
      if (c === "}" && profondeur === 2 && courant) {
        objets.push(courant);
        courant = null;
      }
      profondeur--;
    } else if (courant && profondeur === 2) {
      const cle = /^([A-Za-z_$][\w$]*)\s*:/.exec(tableau.slice(i));
      if (cle && /[{,\s]/.test(tableau[i - 1] ?? " ")) {
        courant.add(cle[1]);
        i += cle[1].length - 1;
      }
    }
  }
  return objets;
}

/** Un tableau littéral d'au moins deux chaînes (`['a', 'b']`). */
function tableauDeChaines(tableau: string): boolean {
  const interieur = tableau.slice(1, -1).trim();
  return /^(?:(['"`])[^'"`]*\1\s*,\s*)+(['"`])[^'"`]*\2\s*,?$/.test(interieur);
}

function autorise(source: string, index: number): boolean {
  const lignes = source.split("\n");
  const n = ligneDe(source, index) - 1;
  return [lignes[n], lignes[n - 1]].some((ligne) => ligne?.includes("statiques: autorisé"));
}

/** Les violations d'un fichier source (exporté pour `statiques.test.ts`). */
export function analyser(fichier: string, source: string): Violation[] {
  const trouvees: Violation[] = [];
  const signaler = (index: number, regle: string, longueur = 60) => {
    if (autorise(source, index)) return;
    if (trouvees.some((v) => v.ligne === ligneDe(source, index))) return;
    const extrait = source.slice(index, index + longueur).split("\n")[0].trim();
    trouvees.push({ fichier, ligne: ligneDe(source, index), regle, extrait });
  };

  // 1. Prop de liste liée à un tableau littéral (Vue `:items="[` ou JSX `items={[`).
  const prop = new RegExp(`(?:^|[\\s<])(?::|v-bind:)?(${NOMS_DE_LISTE})\\s*=\\s*(?:"|\\{)\\s*\\[`, "gm");
  for (const m of source.matchAll(prop)) {
    signaler(m.index! + m[0].search(/\S/), `prop « ${m[1]} » liée à une liste écrite en dur`);
  }

  // 2. v-for sur un tableau littéral.
  for (const m of source.matchAll(/v-for="[^"]*\s(?:in|of)\s+\[/g)) {
    signaler(m.index!, "v-for sur une liste écrite en dur");
  }

  // 5. <option> à valeur fixe (pas `:value` / `value={…}`).
  for (const m of source.matchAll(/<option\b[^>]*?(?<![:\w-])value="([^"]+)"/g)) {
    signaler(m.index!, `option « ${m[1]} » écrite en dur`);
  }

  // 3 et 4. Tableaux littéraux du script.
  for (let i = source.indexOf("["); i >= 0; i = source.indexOf("[", i + 1)) {
    const tableau = tableauA(source, i);
    if (!tableau) continue;

    const entrees = objetsDe(tableau).filter((cles) => [...cles].some((cle) => CLES_D_ENTREE.has(cle)));
    if (entrees.length >= 2) {
      signaler(i, `liste de ${entrees.length} entrées écrite en dur (${[...entrees[0]].join(", ")})`);
      continue;
    }

    if (tableauDeChaines(tableau)) {
      const apres = source.slice(i + tableau.length, i + tableau.length + 12);
      const avant = source.slice(Math.max(0, i - 40), i);
      const nomDeListe = new RegExp(`(?:${NOMS_DE_LISTE})\\w*\\s*(?::[^=]*)?[:=]\\s*$`, "i");
      if (/^\s*(?:as const\s*)?\)?\s*\.map\(/.test(apres) || nomDeListe.test(avant)) {
        signaler(i, "liste de libellés écrite en dur");
      }
    }
  }

  return trouvees.sort((a, b) => a.ligne - b.ligne);
}

/** Un fichier de composant ou de page ; ni déclaration de types ni test. */
export function parcouru(nom: string): boolean {
  return EXTENSIONS.some((ext) => nom.endsWith(ext)) && !nom.endsWith(".d.ts") && !/\.test\.tsx?$/.test(nom);
}

function fichiers(dossier: string, liste: string[] = []): string[] {
  if (!existsSync(dossier)) return liste;
  for (const nom of readdirSync(dossier)) {
    if (IGNORES.has(nom)) continue;
    const chemin = join(dossier, nom);
    if (statSync(chemin).isDirectory()) fichiers(chemin, liste);
    else if (parcouru(nom)) liste.push(chemin);
  }
  return liste;
}

if (import.meta.main) {
  let total = 0;
  let parcourus = 0;

  for (const dossier of DOSSIERS) {
    for (const chemin of fichiers(join(racine, dossier))) {
      const nom = relative(racine, chemin).split(sep).join("/");
      parcourus++;
      for (const v of analyser(nom, readFileSync(chemin, "utf8"))) {
        console.log(`✘ ${v.fichier}:${v.ligne} : ${v.regle}\n    ${v.extrait}`);
        total++;
      }
    }
  }

  console.log(`\n${parcourus} fichier(s) parcouru(s), ${total} liste(s) écrite(s) en dur.`);
  if (total) {
    console.log("Ces listes doivent venir du serveur (props Inertia, `navigation`, référentiels) : D-105.");
    process.exit(1);
  }
}
