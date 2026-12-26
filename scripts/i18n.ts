// Contrôle des traductions (D-036, NFR-04, docs/02 §5.4).
//
// Usage : bun scripts/i18n.ts
//   1. packages/i18n/src/fr.json et en.json ont exactement les mêmes clés ;
//   2. aucun message n'emploie la syntaxe réservée de vue-i18n (`@`, `|`, `$`, accolades autres
//      que `{valeur}`) ;
//   3. toute clé écrite dans le code (Rust, `.vue`, `.ts`, `.tsx` d'apps/backend/src et
//      d'apps/mobile) existe dans les deux fichiers. Une clé est une chaîne littérale
//      `<module>.<objet>.<élément>` dont le premier segment est un module d'apps/backend/src/modules,
//      éventuellement suivie de ses valeurs (`users.user.created?name=…`).
// Les clés jamais employées sont signalées, sans faire échouer.

import { existsSync, readdirSync, readFileSync, statSync } from "node:fs";
import { join, relative, sep } from "node:path";

const racine = join(import.meta.dir, "..");
const DOSSIERS = ["apps/backend/src", "apps/mobile"];
const EXTENSIONS = [".rs", ".vue", ".ts", ".tsx"];
const IGNORES = new Set(["node_modules", "dist", "build", ".expo", "android", "ios"]);

type Arbre = { [cle: string]: string | Arbre };

/** Les clés d'un fichier de traduction, à plat. */
export function aplatir(arbre: Arbre, prefixe = ""): Map<string, string> {
  const cles = new Map<string, string>();
  for (const [nom, valeur] of Object.entries(arbre)) {
    const cle = prefixe ? `${prefixe}.${nom}` : nom;
    if (typeof valeur === "string") cles.set(cle, valeur);
    else for (const [c, v] of aplatir(valeur, cle)) cles.set(c, v);
  }
  return cles;
}

/** Les messages qui casseraient l'analyse de vue-i18n. */
export function syntaxeReservee(cles: Map<string, string>): string[] {
  return [...cles]
    .filter(([, texte]) => /[@|$]/.test(texte) || /\{(?!\w+\})|(?<!\{\w+)\}/.test(texte))
    .map(([cle]) => cle);
}

/** Les clés employées dans un fichier source : chaînes littérales qui commencent par un module. */
export function clesDe(source: string, modules: Set<string>): string[] {
  const trouvees: string[] = [];
  for (const m of source.matchAll(/(["'`])([a-z][a-z0-9_]*(?:\.[a-z0-9_]+){2,})(?:\?[^"'`\n]*)?\1/g)) {
    const cle = m[2]!;
    if (modules.has(cle.split(".")[0]!)) trouvees.push(cle);
  }
  return trouvees;
}

function fichiers(dossier: string, liste: string[] = []): string[] {
  if (!existsSync(dossier)) return liste;
  for (const nom of readdirSync(dossier)) {
    if (IGNORES.has(nom)) continue;
    const chemin = join(dossier, nom);
    if (statSync(chemin).isDirectory()) fichiers(chemin, liste);
    else if (EXTENSIONS.some((e) => nom.endsWith(e)) && !nom.endsWith(".d.ts") && !/\.test\.tsx?$/.test(nom))
      liste.push(chemin);
  }
  return liste;
}

if (import.meta.main) {
  const lire = (langue: string) =>
    aplatir(JSON.parse(readFileSync(join(racine, "packages/i18n/src", `${langue}.json`), "utf8")));
  const fr = lire("fr");
  const en = lire("en");
  const modules = new Set(readdirSync(join(racine, "apps/backend/src/modules")).filter((n) => !n.includes(".")));
  const erreurs: string[] = [];

  for (const cle of fr.keys()) if (!en.has(cle)) erreurs.push(`${cle} : absente de en.json`);
  for (const cle of en.keys()) if (!fr.has(cle)) erreurs.push(`${cle} : absente de fr.json`);
  for (const cle of syntaxeReservee(new Map([...fr, ...en])))
    erreurs.push(`${cle} : syntaxe réservée de vue-i18n (@, |, $ ou accolade isolée)`);

  const employees = new Set<string>();
  let parcourus = 0;
  for (const dossier of DOSSIERS) {
    for (const chemin of fichiers(join(racine, dossier))) {
      parcourus++;
      const nom = relative(racine, chemin).split(sep).join("/");
      const source = readFileSync(chemin, "utf8");
      for (const cle of clesDe(source, modules)) {
        employees.add(cle);
        if (!fr.has(cle) || !en.has(cle)) erreurs.push(`${nom} : clé ${cle} absente des traductions`);
      }
    }
  }

  const inutiles = [...fr.keys()].filter((cle) => !employees.has(cle));
  for (const e of [...new Set(erreurs)]) console.log(`✘ ${e}`);
  if (inutiles.length) console.log(`⚠ ${inutiles.length} clé(s) jamais employée(s) : ${inutiles.join(", ")}`);
  console.log(`\n${fr.size} clé(s), ${parcourus} fichier(s) parcouru(s), ${new Set(erreurs).size} erreur(s).`);
  if (erreurs.length) process.exit(1);
}
