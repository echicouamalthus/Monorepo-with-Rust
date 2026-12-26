// Contrastes WCAG 2.1 des jetons, calculés depuis theme.css dans les deux thèmes (docs/04 §2.1
// et §7, D-070, NFR-03). `bun test packages/tokens` depuis la racine.
//
// Chaque paire est celle d'un composant de packages/ui : changer un jeton qui la fait passer sous
// son seuil casse ce test. Texte : 4,5:1. Composant, focus ou grand texte : 3:1. Un fond
// translucide (`*-soft`) est d'abord posé sur la surface où le composant s'affiche.

import { describe, expect, test } from "bun:test";
import { readFileSync } from "node:fs";
import { join } from "node:path";

type Rgba = [number, number, number, number];

const css = readFileSync(join(import.meta.dir, "theme.css"), "utf8");

function variables(bloc: string): Record<string, string> {
  return Object.fromEntries([...bloc.matchAll(/--color-([\w-]+):\s*(#[0-9a-fA-F]{6,8})/g)].map((m) => [m[1]!, m[2]!]));
}

const sombre = variables(css.match(/@theme\s*\{([\s\S]*?)\n\}/)![1]!);
const clair = { ...sombre, ...variables(css.match(/\[data-theme='light'\]\s*\{([\s\S]*?)\n\}/)![1]!) };

function rgba(hex: string): Rgba {
  const h = hex.slice(1);
  const canal = (i: number) => parseInt(h.slice(i, i + 2), 16);
  return [canal(0), canal(2), canal(4), h.length === 8 ? canal(6) / 255 : 1];
}

/** La couleur vue à l'écran : `dessus` (éventuellement translucide) posée sur `dessous`. */
function poser(dessus: Rgba, dessous: Rgba): Rgba {
  const a = dessus[3];
  return [0, 1, 2].map((i) => dessus[i]! * a + dessous[i]! * (1 - a)).concat(1) as Rgba;
}

function luminance([r, g, b]: Rgba): number {
  const lin = (c: number) => ((c /= 255) <= 0.03928 ? c / 12.92 : ((c + 0.055) / 1.055) ** 2.4);
  return 0.2126 * lin(r) + 0.7152 * lin(g) + 0.0722 * lin(b);
}

export function rapport(a: Rgba, b: Rgba): number {
  const [claire, foncee] = [luminance(a), luminance(b)].sort((x, y) => y - x);
  return (claire! + 0.05) / (foncee! + 0.05);
}

const TEXTE = 4.5;
const COMPOSANT = 3;

/** [premier plan, fond, posé sur (pour un fond translucide), seuil, où] */
type Paire = [string, string, string | null, number, string];

const PAIRES: Paire[] = [
  ["text-primary", "bg", null, TEXTE, "texte courant"],
  ["text-primary", "surface", null, TEXTE, "cartes, champs"],
  ["text-primary", "surface-raised", null, TEXTE, "menus, bouton secondaire, badge neutre"],
  ["text-muted", "bg", null, TEXTE, "description de page"],
  ["text-muted", "surface", null, TEXTE, "aide, placeholder, tendance d'un indicateur"],
  ["text-muted", "surface-raised", null, COMPOSANT, "pouce de l'interrupteur éteint"],
  ["accent-text", "bg", null, TEXTE, "lien rouge"],
  ["accent-text", "surface-raised", null, TEXTE, "coche de l'option choisie"],
  ["on-accent", "accent-strong", null, TEXTE, "bouton primaire, badge accent, indicateur accent"],
  ["on-accent", "accent", null, COMPOSANT, "coche, pouce de l'interrupteur allumé"],
  ["accent", "bg", null, COMPOSANT, "anneau de focus, case cochée, onglet actif"],
  ["accent", "surface", null, COMPOSANT, "anneau de focus sur une carte"],
  ["text-muted", "surface", null, COMPOSANT, "bord des cases et radios"],
  ["on-inverse", "inverse", null, TEXTE, "infobulle, vue choisie"],
  ["on-inverse", "neutral-soft", null, TEXTE, "initiales de l'avatar"],
  ["on-inverse", "danger", null, TEXTE, "bouton danger"],
  ["danger", "bg", null, TEXTE, "message d'erreur sous un champ"],
  ["danger", "surface", null, COMPOSANT, "bord d'un champ en erreur"],
  ["success", "success-soft", "surface", TEXTE, "badge success"],
  ["warning", "warning-soft", "surface", TEXTE, "badge warning"],
  ["danger", "danger-soft", "surface", TEXTE, "badge danger"],
  ["success", "success-soft", "surface", TEXTE, "message de retour (posé sur une surface)"],
  ["inverse", "surface-raised", null, COMPOSANT, "bord d'un champ au focus (T1-08)"],
  ["danger", "surface-raised", null, COMPOSANT, "bord d'un champ en erreur (T1-08)"],
  ["text-muted", "surface-raised", null, TEXTE, "placeholder d'un champ, raccourci de la recherche (T1-08)"],
  ["success", "surface-raised", null, COMPOSANT, "icône du toast (T1-08)"],
  ["accent-text", "surface", null, TEXTE, "« parcourir » du dépôt de fichier (T1-08)"],
];

/**
 * Paires sous leur seuil dont la correction attend une décision (07 §0, règle 6 : une décision
 * *Proposé* n'entre pas dans le code). Le test vérifie qu'elles échouent toujours : quand le
 * jeton est corrigé, il casse pour rappeler de retirer l'exception.
 */
const EN_ATTENTE: Record<string, string> = {};

describe.each([
  ["sombre", sombre],
  ["clair", clair],
])("thème %s", (theme, jetons) => {
  const couleur = (nom: string) => {
    expect(jetons[nom], `jeton --color-${nom} absent de theme.css`).toBeDefined();
    return rgba(jetons[nom]!);
  };

  test.each(PAIRES)("%s sur %s (%s) ≥ %d — %s", (devant, fond, support, seuil) => {
    const vu = support ? poser(couleur(fond), couleur(support)) : couleur(fond);
    const valeur = rapport(couleur(devant), vu);
    const decision = EN_ATTENTE[`${theme} · ${devant} sur ${fond}`];
    if (decision) {
      expect(valeur, `passe désormais : retirez l'exception ${decision} de EN_ATTENTE`).toBeLessThan(seuil);
    } else {
      expect(valeur).toBeGreaterThanOrEqual(seuil);
    }
  });
});

test("le calcul retrouve les rapports du tableau de 04 §2.1", () => {
  const arrondi = (a: string, b: string, sur?: string) =>
    Math.round(rapport(rgba(a), sur ? poser(rgba(b), rgba(sur)) : rgba(b)) * 100) / 100;
  expect(arrondi("#ffffff", "#d40f0f")).toBe(5.42);
  expect(arrondi("#ff1616", "#080808")).toBe(5.13);
  expect(arrondi("#ffffff", "#ff1616")).toBe(3.9);
  expect(arrondi("#9b9b9b", "#161616")).toBe(6.51);
  // 04 arrondissait l'opacité `14` à 8 % ; elle vaut 20/255.
  expect(arrondi("#0a7a40", "#0a7a4014", "#ffffff")).toBe(4.86);
});
