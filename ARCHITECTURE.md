# Architecture cible de `apps/backend`

> **Document historique depuis le 19/12/2026.** L'architecture en vigueur est décrite dans [`docs/02_TRD_NITRO.md`](docs/02_TRD_NITRO.md), et les décisions du §4 sont reprises dans le registre [`docs/07_REGISTRE_DECISIONS_NITRO.md`](docs/07_REGISTRE_DECISIONS_NITRO.md), qui fait foi (décisions 1 à 6 → D-021, D-022, D-023, D-026, F/blog, D-025). Changement principal : le front est désormais en **Vue** (D-013), pas en React. Les §1 et §2 (analyse des deux projets de référence, correspondance avec Laravel Rust 0.2) restent valables comme justification.

Analyse du 06/12/2026, faite sur le code des deux références :
- [filipebraida/adonisjs-starter-kit](https://github.com/filipebraida/adonisjs-starter-kit/tree/main/apps/web) (`apps/web`) : AdonisJS 7, Inertia, React 19 ;
- [ModularThink/modular-demo-vue](https://github.com/ModularThink/modular-demo-vue/tree/main) : Laravel 12 (PHP), Inertia, Vue 3.

Le but est de les reproduire avec **Laravel Rust 0.2 + Inertia + React** (front généré par `laravel new backend --rust`).

---

## 1. Ce que chaque référence apporte

### Starter Adonis : l'organisation **à l'intérieur** d'un module

Chaque domaine métier est un module `app/<module>/` : `core`, `auth`, `users`, `notifications`, `analytics`, `marketing`, `help`. Un module a **un dossier par rôle** :

| Dossier | Rôle | Règle |
|---|---|---|
| `controllers/` | entrée HTTP | méthodes de ressource (`index`, `store`…) ou une seule action |
| `validators/` | valider les entrées | un fichier par entité |
| `policies/` | qui peut faire quoi | **toute route qui modifie passe par une policy, avant la validation** |
| `actions/` | cas d'usage en écriture | une méthode `handle(input)` ; **une action n'appelle jamais une autre action** |
| `queries/` | lectures | lecture seule |
| `transformers/` | modèle → données de la page | une variante par écran : `forList`, `forEdit`, `forSharedProps` |
| `listeners/`, `workflows/` | effets de bord (mail, notification) | **jamais dans une action** : action → événement → listener → workflow |
| `enums/capability` | les droits du module | `<domaine>.<action>`, ex. `users.invite` |
| `ui/pages/`, `ui/components/`, `ui/layouts/` | le front du module | la page `users/index` vit dans `app/users/ui/pages/index.tsx` |
| `resources/lang/`, `tests/`, `database/` | traductions, tests, migrations | rangés dans le module |

Règles de dépendance, vérifiées par le lint :
- `core` n'importe aucun module ;
- `auth` (l'identité : `User`, mots de passe, rôles) n'importe que `core` ;
- toute autre dépendance entre modules doit être déclarée ;
- seule la « racine de composition » (le middleware Inertia et `core/ui/app`) importe tout.

Côté front :
- `packages/ui` (`@app/ui`, D-107) contient les composants de base de la maquette sur Reka UI, « bêtes » : sans texte, sans traduction, sans appel au serveur ;
- `core/ui` contient des enveloppes qui connaissent Inertia : `Form`, `Field`, `DataTable`, `useCan`… ;
- les props partagées par toutes les pages sont `user`, `authz` (les droits), `impersonation`, `flash` et `locale`.

Les rôles sont stockés en base (bibliothèque `@adonis-agora/authz`). Les capabilities, elles, sont déclarées dans le code de chaque module.

### modular-demo-vue : le **branchement** des modules

- **Un `ServiceProvider` par module.** Ils sont listés explicitement dans `bootstrap/providers.php`.
- **Un `BaseServiceProvider` commun** (module `Support`) branche automatiquement trois groupes de routes s'ils existent :
  - `routes/app.php` : préfixe `/admin`, avec connexion obligatoire ;
  - `routes/site.php` : le site public ;
  - `routes/api.php`.
- **Chaque provider charge ses propres migrations.**
- **Le module `Acl` gère les rôles et les permissions en base**, avec un écran pour les modifier. Les permissions ont des noms du type `"Blog: Post - Edit"`, et le rôle `root` passe toutes les vérifications.
- **Une route déclare son droit** avec `->can('Blog: Post - List')`.
- **Le front n'est pas dans les modules.** Il est rangé dans `resources/js/Pages/BlogPost/…`, avec une bibliothèque de composants `App*` importés automatiquement, et un front séparé pour le site public (`resources-site/`).

### Conclusion

Il faut prendre **l'intérieur des modules d'Adonis** (plus complet, et déjà en React) et **le branchement de Modular**. Ce branchement existe tel quel dans Laravel Rust : `ServiceProvider`, `with_providers`, des migrations par module.

---

## 2. Correspondance avec Laravel Rust 0.2

| Besoin | Adonis / Modular | Laravel Rust 0.2 | Statut |
|---|---|---|---|
| Enregistrer un module | `providers.php` | `with_providers(modules::register)` + `impl ServiceProvider` | vérifié en v1 |
| Migrations par module | `loadMigrationsFrom` | `laravel::db::migrations!(…)` + `app.migrations().add(…)` | vérifié en v1 |
| Groupes de routes communs | `BaseServiceProvider::map()` | fonctions de `core` : `authenticated_web`, `guest_web`, `public_api`, `protected_api` | vérifié en v1 |
| Policy **avant** validation | `bouncer.authorize` puis `validateUsing` | `#[validate(authorize(Policy::create))]` : `Valid<T>` autorise puis valide | vérifié en v1 |
| Événements → listeners | `emitter.on` + `start/events.ts` | `#[derive(Event)]` + `#[listener]`, découverts automatiquement | vérifié en v1 |
| Effets en arrière-plan | workflows durables | queues / jobs (`docs/queues.md`) ; crate `laravel-rust-workflow` présente | **à étudier** |
| Pages dans les modules | `import.meta.glob('/app/*/ui/pages/**')` | `resolve` adapté dans `resources/js/app.tsx` + `app.html` | vérifié en v1 |
| Props partagées | `InertiaMiddleware.share()` | `HandleInertiaRequests::share()` | doc |
| Types des props côté React | codegen Adonis | `contracts.rs` dans chaque module (specta) → `laravel contracts:export` → `packages/contracts` | vérifié (étape G) |
| Traductions par module | `resources/lang` du module | pas de réglage de langue en 0.2 : `label` + `.message("…")` littéral sur chaque règle | vérifié (étape F) |

⚠️ **Piège vérifié dans le code du framework** : dans les tests, `assert_inertia().component("users/index")` vérifie que la page existe, mais **seulement dans `resources/js/pages`** (`testing/response.rs`). Avec des pages rangées dans les modules, ce contrôle échoue tant que `resources/js/pages` existe. **Décision 2 (§4)** : les pages vont dans les modules, la page `Error` aussi, le dossier `resources/js/pages` disparaît et un petit test maison remplace ce contrôle.

---

## 3. Architecture proposée

```text
apps/backend/
  src/
    lib.rs  main.rs
    bootstrap/                racine de composition (≈ bootstrap/ de Laravel) : la seule partie qui importe tous les modules
      mod.rs                  configure() : providers, auth, middleware
      config/                 cors, connexion PostgreSQL
      routes/                 404 web et API, /api/version
      middleware/             HandleInertiaRequests : props partagées (SharedProps)
      console/                commandes (contracts:export) et planificateur
      contracts/              assemble les contrats de tous les modules
      seeders/                seeder par défaut : appelle ceux des modules
      testing/                aides des tests (app::testing)
    modules/
      mod.rs                  liste des providers (≈ bootstrap/providers.php)
      core/                   ≈ core d'Adonis + Support de Modular ; n'importe AUCUN module
        routing.rs            groupes de routes communs (web connecté, invité, api…)
        authz/                type Capability, vérification des droits
        ui/                   app (resolve des pages), layouts (app, admin), composants Inertia, hooks
      auth/                   identité : User, connexion, jetons, rôles ; n'importe que core
      users/                  administration des utilisateurs, impersonation, réglages du compte
      <metier>/               un module par domaine
        mod.rs  provider.rs  routes.rs
        controllers/  validators/  policies/  actions/  queries/  transformers/
        models/  events/  listeners/  enums/ (capabilities)
        database/{migrations,seeders}/   (core : cache, jobs ; auth : users, sessions, rôles, jetons)
        contracts.rs          props des pages, réponses API, et (via les validators) formulaires, exportés en TS
        ui/{pages,components}/
  resources/js/app.tsx        point d'entrée Vite : trouve les pages des modules
  resources/views/app.html    vue racine Inertia
  tests/<module>/main.rs      un exécutable de tests par module (core, auth, users, blog) + bootstrap (architecture, contrats, routes globales)
packages/contracts/           types TS générés depuis les `contracts.rs` des modules (`laravel contracts:export`), pour les pages et le mobile
packages/ui/                  composants de base du web (atomes et molécules de 04 §4) sur Reka UI, avec leurs tests (`vp test`)
```

Règles reprises d'Adonis, adaptées à Rust :
1. **Dépendances entre modules** : `core` ← `auth` ← le reste, avec une liste autorisée. Rust ne l'impose pas tout seul. Un test peut scanner les `use crate::modules::x` et échouer sur une dépendance non déclarée, comme le lint d'Adonis.
2. **Toute mutation passe par une policy avant la validation**, via `#[validate(authorize(...))]`.
3. **Une action = un cas d'usage.** Elle n'appelle pas d'autre action et n'envoie pas de mail : elle émet un événement.
4. **Les transformers ont une fonction par écran** (`to_list`, `to_edit`, `to_shared`) plutôt qu'un seul DTO.
5. **Les composants de base sont sans logique** et ne portent pas de texte en dur ; les enveloppes Inertia vivent dans `core/ui`.

---

## 4. Décisions

| # | Question | Décision (06/12/2026) |
|---|---|---|
| 1 | Rôles et permissions | ✅ **En base**, avec un écran d'admin. Laravel Rust 0.2 n'a rien de prêt : tables `roles`, `role_user` (`BelongsToMany`) et `role_capability` (le nom de la capability en texte, choisi le 07/12 plutôt qu'une table `permissions` à synchroniser). Les capabilities sont déclarées dans le code de chaque module (comme Adonis) ; un rôle `is_super` les a toutes. `core` vérifie un droit via le contrat `Authorizer`, implémenté par `auth` (étape D). |
| 2 | Où vivent les pages React | ✅ **Dans les modules** (`src/modules/<m>/ui/pages/`), avec un test maison qui remplace le contrôle de `resources/js/pages` (§2). |
| 3 | Zones de l'interface | ✅ **App + admin** : deux coques de mise en page, pas de site public. |
| 4 | Effets de bord | à décider avant le premier mail (recommandation : une queue). En attendant, `PostPublished` a un listener synchrone qui journalise. |
| 5 | Premier contenu métier | ✅ **Blog** (07/12/2026), comme le module Blog de Modular : articles, catégories, tags, images, éditeur riche (TipTap, HTML nettoyé par `ammonia`). L'**auteur est une entité à part** (`authors.user_id` optionnel) en vue d'un RBAC avec audit ; **choix A** : un article publié n'est modifiable que par un éditeur (`blog.publish`). |
| 6 | Où vivent les contrats front ↔ back | ✅ **Dans chaque module** (`contracts.rs`, 11/12/2026), pas dans un crate commun : un module reste un dossier complet. Sorties (props, réponses API) et formulaires (validators) dérivent `specta::Type` ; `laravel contracts:export` écrit `packages/contracts/src/generated.ts` avec les tables `Pages` et `Capability` ; `tests/contracts.rs` vérifie qu'il est à jour. Routes typées (Wayfinder) : plus tard. |

---

## 5. Ordre de construction proposé (après B, B2, A2)

1. **C – socle `core`** : groupes de routes, `authz`, résolution des pages de modules, layouts app/admin, page `Error`. On supprime la page d'exemple générée.
2. **D – `auth`** : `User`, connexion web (session) et API (jetons), rôles (selon la décision 1).
3. **E – `users`** : liste, création, édition, suppression, impersonation, réglages du compte. C'est l'écran de référence des deux kits.
4. **F – premier module métier** (selon la décision 5), en recopiant la forme de `users`.
5. **G – `contracts`** branché sur les pages React : les types des props sont générés depuis Rust.

Chaque étape aura sa section dans `SETUP.md`, sera testée avant d'être appliquée, puis vérifiée.
