// Tests de `i18n.ts` : `bun test scripts`. couvre: CA-23

import { describe, expect, test } from "bun:test";

import { aplatir, clesDe, syntaxeReservee } from "./i18n";
import { parseMessage, translate } from "../packages/i18n/src/index";

const modules = new Set(["core", "users", "blog"]);

describe("contrôle des clés", () => {
  test("aplatit les fichiers de traduction", () => {
    expect([...aplatir({ users: { user: { created: "x", deleted: "y" } } }).keys()]).toEqual([
      "users.user.created",
      "users.user.deleted",
    ]);
  });

  test("trouve les clés en Rust, en Vue et en TS, avec ou sans valeurs", () => {
    const rust = `.message("core.validation.max_length?max=:max") ; message("users.user.created", &[("name", n)])`;
    expect(clesDe(rust, modules)).toEqual(["core.validation.max_length", "users.user.created"]);
    expect(clesDe(`{{ t('core.shell.home') }} :label="t(\`blog.nav.tags\`)"`, modules)).toEqual([
      "core.shell.home",
      "blog.nav.tags",
    ]);
  });

  test("ignore les droits, les réglages et les noms de pages", () => {
    expect(clesDe(`"users.view" "navigation.order" 'blog/posts/edit' "general.default.locale"`, modules)).toEqual([]);
  });

  test("refuse la syntaxe réservée de vue-i18n", () => {
    const cles = new Map([
      ["a.b.ok", "Bonjour {name}."],
      ["a.b.at", "nom@exemple.com"],
      ["a.b.pipe", "un | deux"],
      ["a.b.brace", "ouvert {"],
    ]);
    expect(syntaxeReservee(cles)).toEqual(["a.b.at", "a.b.pipe", "a.b.brace"]);
  });
});

describe("messages du serveur", () => {
  test("sépare la clé de ses valeurs encodées", () => {
    expect(parseMessage("users.user.created?name=Zo%C3%A9%20%C2%AB%20%26")).toEqual({
      key: "users.user.created",
      params: { name: "Zoé « &" },
    });
    expect(parseMessage("Not Found")).toEqual({ key: "Not Found", params: {} });
  });

  test("traduit dans les deux langues, valeurs comprises", () => {
    expect(translate("fr", "core.validation.max_length?max=255")).toBe("255 caractères au plus.");
    expect(translate("en", "users.user.created?name=Nina")).toBe("User “Nina” created.");
    expect(translate("en", "texte libre")).toBe("texte libre");
  });
});
