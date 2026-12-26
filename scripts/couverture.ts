// Contrôle de couverture des identifiants du dossier docs/ (D-004, D-082).
//
// Usage : bun scripts/couverture.ts [--strict]
//   - vérifie que chaque exigence de 01 (FR, SEC, NFR, CA) et chaque écran de 03
//     (S, M, E, MS, ME) est couvert par au moins une tâche de 06 ;
//   - vérifie que chaque tâche de 06 est rangée dans une livraison de 08 et que
//     chaque CA est vérifié à un point d'arrêt ;
//   - vérifie le backlog 09 (rangs, statuts, priorités, vagues, FR portés) et
//     affiche ses comptes, jamais écrits à la main (D-084) ;
//   - vérifie que chaque décision D-xxx citée existe dans 07 et que chaque règle
//     RG-xx citée existe dans 00 ;
//   - liste les critères d'acceptation (CA) sans test marqué `couvre: CA-xx`
//     dans apps/*/tests (avertissement ; erreur avec --strict).
// Les identifiants sont cherchés comme des mots entiers : `NFR-01` ne compte
// jamais pour `FR-01` (leçon du dossier AGREMENTS).

import { existsSync, readdirSync, readFileSync, statSync } from "node:fs";
import { join } from "node:path";

const racine = join(import.meta.dir, "..");
const docs = join(racine, "docs");
const strict = process.argv.includes("--strict");

function lire(nom: string): string {
  return readFileSync(join(docs, nom), "utf8");
}

const PREFIXES = "FR-|SEC-|NFR-|CA-|RG-|D-|MS|ME|S|M|E";

// Développe les plages « FR-020 à FR-026 », « M80 à M83 », « ME01 à ME03 ».
function developperPlages(texte: string): string {
  const plage = new RegExp(`(?<![A-Za-z0-9-])(${PREFIXES})(\\d+) à (?:\\1)?(\\d+)(?![A-Za-z0-9])`, "g");
  return texte.replace(plage, (_m, prefixe: string, debut: string, fin: string) => {
    const largeur = debut.length;
    const a = Number(debut);
    const b = Number(fin);
    if (!(b > a) || b - a > 200) return _m;
    const ids: string[] = [];
    for (let n = a; n <= b; n++) ids.push(prefixe + String(n).padStart(largeur, "0"));
    return ids.join(", ");
  });
}

// Identifiants d'une famille, comme mots entiers.
// `plages = false` : seules les bornes d'une plage comptent (pour D et RG, dont la
// numérotation a des trous voulus : « D-001 à D-080 » ne cite pas D-007).
function extraire(texte: string, prefixe: string, plages = true): Set<string> {
  const re = new RegExp(`(?<![A-Za-z0-9-])${prefixe}\\d+(?![A-Za-z0-9])`, "g");
  return new Set((plages ? developperPlages(texte) : texte).match(re) ?? []);
}

// Identifiants définis : première cellule d'une ligne de tableau.
function definis(texte: string, prefixe: string): Set<string> {
  const re = new RegExp(`^\\| (${prefixe}\\d+(?: à (?:${prefixe})?\\d+)?) \\|`, "gm");
  const ids = new Set<string>();
  for (const m of texte.matchAll(re)) for (const id of extraire(m[1], prefixe)) ids.add(id);
  return ids;
}

function entreDoc(texte: string, debut: string, fin: string): string {
  const i = texte.indexOf(debut);
  const j = texte.indexOf(fin);
  if (i < 0 || j < 0 || j < i) throw new Error(`marqueurs ${debut} / ${fin} introuvables`);
  return texte.slice(i, j);
}

const d00 = lire("00_ANALYSE_MERISE_NITRO.md");
const d01 = lire("01_PRD_NITRO.md");
const d03 = lire("03_APPFLOW_NITRO.md");
const d06 = lire("06_PLAN_IMPLEMENTATION_NITRO.md");
const d07 = lire("07_REGISTRE_DECISIONS_NITRO.md");
const taches = entreDoc(d06, "<!-- taches:debut -->", "<!-- taches:fin -->");

let erreurs = 0;
let avertissements = 0;

function rapport(titre: string, ids: string[], grave = true): void {
  if (ids.length === 0) {
    console.log(`✔ ${titre}`);
    return;
  }
  if (grave) erreurs += ids.length;
  else avertissements += ids.length;
  console.log(`${grave ? "✘" : "⚠"} ${titre} (${ids.length}) : ${ids.join(", ")}`);
}

const tri = (s: Iterable<string>) =>
  [...s].sort((a, b) => a.localeCompare(b, "fr", { numeric: true }));

// 1. Exigences de 01 et écrans de 03 couverts par une tâche de 06.
for (const prefixe of ["FR-", "SEC-", "NFR-", "CA-"]) {
  const attendus = definis(d01, prefixe);
  const couverts = extraire(taches, prefixe);
  rapport(`${prefixe}* de 01 couverts par une tâche (${attendus.size})`, tri([...attendus].filter((id) => !couverts.has(id))));
  rapport(`${prefixe}* cités dans les tâches mais absents de 01`, tri([...couverts].filter((id) => !attendus.has(id))));
}
for (const prefixe of ["MS", "ME", "S", "M", "E"]) {
  const attendus = definis(d03, prefixe);
  const couverts = extraire(taches, prefixe);
  rapport(`${prefixe}xx de 03 couverts par une tâche (${attendus.size})`, tri([...attendus].filter((id) => !couverts.has(id))));
  rapport(`${prefixe}xx cités dans les tâches mais absents de 03`, tri([...couverts].filter((id) => !attendus.has(id))));
}

// 1 bis. Chaque tâche de 06 est rangée dans une livraison de 08.
const d08 = lire("08_PLAN_CONSTRUCTION_NITRO.md");
const tachesDefinies = new Set([...taches.matchAll(/^\| (T\d-\d\d|TM-\d\d) \|/gm)].map((m) => m[1]));
const tachesLivrees = new Set(entreDoc(d08, "## 2.", "## 4.").match(/(?<![A-Za-z0-9-])(?:T\d-\d\d|TM-\d\d)(?![0-9])/g) ?? []);
rapport(`tâches de 06 rangées dans une livraison de 08 (${tachesDefinies.size})`, tri([...tachesDefinies].filter((id) => !tachesLivrees.has(id))));
rapport("tâches citées dans 08 mais absentes de 06", tri([...tachesLivrees].filter((id) => !tachesDefinies.has(id))));
const caLivres = extraire(d08, "CA-");
rapport("CA de 01 vérifiés à un point d'arrêt de 08", tri([...definis(d01, "CA-")].filter((id) => !caLivres.has(id))));

// 1 ter. Backlog 09 : cohérence et comptes calculés (D-084).
const d09 = lire("09_BACKLOG_PRODUIT_NITRO.md");
const backlog = entreDoc(d09, "<!-- backlog:debut -->", "<!-- backlog:fin -->");
const STATUTS = ["À faire", "En cours", "Construite", "Terminée", "Reportée"];
const ORDRE_PRIO: Record<string, number> = { M: 3, S: 2, C: 1, W: 0 };
const prioFr = new Map<string, string>();
for (const m of d01.matchAll(/^\| (FR-\d+) \|[^|]*\| ([MSCW]) \|/gm)) prioFr.set(m[1], m[2]);
const livraisonDeTache = new Map<string, string>();
// Toute la ligne : les tâches de construction et les tâches de maquette (TM)
// exigées en prérequis appartiennent à cette livraison.
// Seulement le tableau du §2 (pas le journal du §4, qui cite aussi des tâches).
const vueEnsemble08 = entreDoc(d08, "## 2.", "## 3.");
for (const m of vueEnsemble08.matchAll(/^\| (LIV-\d) \|([^\n]*)$/gm))
  for (const t of m[2].match(/T\d-\d\d|TM-\d\d/g) ?? []) livraisonDeTache.set(t, m[1]);
const lignes = [...backlog.matchAll(/^\| ([\d.]+) \| ([A-Z]+-\d+) \|([^|]*)\| ([MSCW]) \| (LIV-\d) \| ([^|]*) \| ([^|]*) \| ([^|]*) \|/gm)];
const pbBacklog: string[] = [];
const vus = new Set<string>();
let precedent = { rang: -Infinity, vague: -1 };
const frPortes = new Set<string>();
const comptes = { prio: new Map<string, number>(), vague: new Map<string, number>(), statut: new Map<string, number>() };
const plus = (m: Map<string, number>, k: string) => m.set(k, (m.get(k) ?? 0) + 1);
for (const l of lignes) {
  const [, rangTxt, id, , prio, vague, couvre, tache, statutBrut] = l;
  const rang = Number(rangTxt);
  const statut = statutBrut.trim();
  const numVague = Number(vague.slice(4));
  if (vus.has(id)) pbBacklog.push(`${id} en double`);
  vus.add(id);
  if (rang <= precedent.rang) pbBacklog.push(`${id} : rang ${rangTxt} non croissant`);
  if (numVague < precedent.vague) pbBacklog.push(`${id} : ${vague} après une vague plus avancée`);
  precedent = { rang, vague: numVague };
  if (!STATUTS.includes(statut)) pbBacklog.push(`${id} : statut inconnu « ${statut} »`);
  const t = tache.trim();
  if (!tachesDefinies.has(t)) pbBacklog.push(`${id} : tâche ${t} absente de 06`);
  else if (livraisonDeTache.get(t) !== vague) pbBacklog.push(`${id} : ${vague} mais ${t} est en ${livraisonDeTache.get(t) ?? "aucune livraison"}`);
  const frs = [...extraire(couvre, "FR-")];
  for (const fr of frs) {
    if (!prioFr.has(fr)) pbBacklog.push(`${id} : ${fr} absent de 01`);
    frPortes.add(fr);
  }
  for (const pre of ["SEC-", "NFR-", "CA-"])
    for (const x of extraire(couvre, pre)) if (!definis(d01, pre).has(x)) pbBacklog.push(`${id} : ${x} absent de 01`);
  const attendue = frs.length === 0 ? "M" : frs.map((f) => prioFr.get(f) ?? "W").sort((a, b) => ORDRE_PRIO[b] - ORDRE_PRIO[a])[0];
  if (prio !== attendue) pbBacklog.push(`${id} : priorité ${prio}, attendue ${attendue}`);
  plus(comptes.prio, prio);
  plus(comptes.vague, vague);
  plus(comptes.statut, statut);
}
const lignesTableau = (backlog.match(/^\| [\d.]+ \|/gm) ?? []).length;
if (lignesTableau !== lignes.length) pbBacklog.push(`${lignesTableau - lignes.length} ligne(s) du backlog mal formée(s)`);
rapport(`backlog cohérent (${lignes.length} stories)`, pbBacklog);
rapport("FR de 01 portés par une story", tri([...prioFr.keys()].filter((fr) => !frPortes.has(fr))));
const fmt = (m: Map<string, number>) => tri(m.keys()).map((k) => `${k} ${m.get(k)}`).join(" · ");
console.log(`  comptes — priorité : ${fmt(comptes.prio)}`);
console.log(`  comptes — vague : ${fmt(comptes.vague)}`);
console.log(`  comptes — statut : ${fmt(comptes.statut)}`);

// 2. Décisions et règles citées partout existent.
const decisions = definis(d07, "D-");
const regles = definis(d00, "RG-");
const tousLesDocs = readdirSync(docs).filter((f) => f.endsWith(".md"));
const dCites = new Set<string>();
const rgCites = new Set<string>();
for (const f of tousLesDocs) {
  const t = lire(f);
  for (const id of extraire(t, "D-", false)) if (/^D-\d{3}$/.test(id)) dCites.add(id);
  for (const id of extraire(t, "RG-", false)) rgCites.add(id);
}
rapport(`décisions citées présentes dans 07 (${decisions.size} définies)`, tri([...dCites].filter((id) => !decisions.has(id))));
rapport(`règles citées présentes dans 00 (${regles.size} définies)`, tri([...rgCites].filter((id) => !regles.has(id))));
const proposees = [...d07.matchAll(/^\| (D-\d{3}) \|[^\n]*\| Proposé \|/gm)].map((m) => m[1]);
rapport("décisions encore au statut Proposé (rien ne doit être codé dessus)", proposees, false);

// 3. Critères d'acceptation marqués dans les tests.
function fichiers(dossier: string): string[] {
  if (!existsSync(dossier)) return [];
  return readdirSync(dossier).flatMap((nom) => {
    if (nom === "node_modules" || nom === "target") return [];
    const chemin = join(dossier, nom);
    return statSync(chemin).isDirectory() ? fichiers(chemin) : [chemin];
  });
}
const sourcesTests = [join(racine, "apps", "backend", "tests"), join(racine, "apps", "mobile", "__tests__")]
  .flatMap(fichiers)
  .filter((f) => /\.(rs|ts|tsx)$/.test(f))
  .map((f) => readFileSync(f, "utf8"))
  .join("\n");
const caTestes = new Set<string>();
for (const m of sourcesTests.matchAll(/couvre\s*:\s*([^\n]*)/g)) for (const id of extraire(m[1], "CA-")) caTestes.add(id);
const caAttendus = definis(d01, "CA-");
rapport(
  `CA marqués « couvre: CA-xx » dans un test (${caTestes.size}/${caAttendus.size})`,
  tri([...caAttendus].filter((id) => !caTestes.has(id))),
  strict,
);

console.log(`\n${erreurs} erreur(s), ${avertissements} avertissement(s).`);
process.exit(erreurs > 0 ? 1 : 0);
