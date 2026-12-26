# 02 — TRD · Nitro (architecture technique)

| Champ | Valeur |
|---|---|
| Version | 0.6 |
| Date | 2026-12-19 |
| Statut | **Validé** par le porteur le 2026-12-19 · v0.3 : routes en trois fichiers (D-095), navigation (D-096), zones (D-097), retrait du blog (D-098) · v0.4 : ordre personnel de la barre (D-099) · v0.5 : ordre de l'organisation (D-100), widgets de l'accueil §4.6 (D-101) · v0.6 : garde-fous des widgets (D-102) |
| Dépend de | 00 (glossaire, RG), 01 (FR, SEC, NFR), 07 (décisions) |
| Préséance | Le registre 07 fait foi (D-001). Ce document **remplacera** `ARCHITECTURE.md` une fois validé : le §3 de ce dernier y est repris et mis à jour. |
| Vérifié contre | `Cargo.toml`, `apps/backend/package.json`, `docker-compose.yml`, la doc locale `laravel-rust-0.2.0/docs` (queues, encryption, rate-limiting, session, scheduling, social-login, inertia), le changelog Expo |

Les décisions nouvelles de ce document (D-060 à D-069) ont été validées le 2026-12-19.

---

## 1. Vue d'ensemble

```text
            ┌──────────────── navigateur ────────────────┐        ┌──────── Android ────────┐
            │  Vue 3 + Inertia (zones site / app / admin) │        │  Expo (React Native)     │
            │  vue-i18n · Tailwind v4 · Reka UI           │        │  Uniwind · i18next       │
            └───────────────┬────────────────────────────┘        └───────────┬──────────────┘
                            │ session + cookie XSRF                            │ Bearer (jeton d'accès)
                            ▼                                                  ▼
 ┌──────────────────────────────────── apps/backend (Laravel Rust 0.2) ─────────────────────────────┐
 │  routes web (Inertia)                     routes /api/v1 (JSON)                                  │
 │  bootstrap/ ── modules : core · auth · users · teams · rbac · audit · settings ·                │
 │                          integrations · notifications · blog                                    │
 │  policies ▸ validation ▸ action (+ audit, même transaction) ▸ événement ▸ listener ▸ job        │
 └───────────────┬───────────────────────────────────────────────┬──────────────────────────────────┘
                 ▼                                               ▼
        PostgreSQL 18 (Docker, 5433)                 worker `queue:work` + planificateur
        tables métier, sessions, jobs,               mails (SMTP), SMS, Teams, Slack,
        failed_jobs, cache                           webhooks, expiration des invitations
```

Principes :
- **un seul back-end**, deux fronts ;
- **les types viennent de Rust** (`packages/contracts`, D-025), y compris pour le mobile ;
- **les droits sont toujours vérifiés côté serveur** (SEC-04) ;
- **aucune action n'attend un service externe** (NFR-08).

## 2. Pile et versions

Les versions déjà en place sont relevées dans les manifestes. Les nouvelles sont **figées à la tâche qui les installe** et reportées ici.

| Couche | Élément | Version | État |
|---|---|---|---|
| Langage | Rust, édition 2024 | ≥ 1.99 | en place |
| Framework | `laravel-rust` (features `database-postgres`, `redis`, `sqs`) | 0.2 | en place |
| Contrats | `specta` / `specta-serde` / `specta-typescript` | `=2.0.0-rc.28` / `=0.0.15` / `=0.0.15` | en place, figés |
| HTML sûr | `ammonia` | 4.2 | en place (blog) |
| Empreintes | `sha2`, `hex` | 0.11 / 0.4 | en place |
| 2FA | `totp-rs` | dernière stable | à ajouter (D-053) |
| HMAC webhooks | `hmac` | compatible `sha2` 0.11 | à ajouter |
| Import | `csv` | dernière stable | à ajouter (D-057) |
| Base | PostgreSQL | 18 (image Docker) | en place, port 5433 (D-019) |
| Outils JS | Bun | ≥ 1.4 | en place |
| Build web | Vite+ (`vp`), `laravel-vite-plugin` | 8.3 / 3.2 | en place |
| Web | Vue 3, `@inertiajs/vue3` | 3.x | a remplacé React le 2026-12-24 (D-013, T1-05) |
| Web | Tailwind CSS (`@tailwindcss/vite`) | 4.3 | en place |
| Web | Reka UI | 2.12 | en place dans `packages/ui` (D-018, D-107) |
| Web | `vue-i18n`, `@tiptap/vue-3` | dernières stables | à ajouter (D-068) |
| Tests web | Vitest (`vp test`), `@vue/test-utils`, happy-dom | 2.6 / 21 | en place dans `packages/ui` |
| Mobile | Expo SDK | **58** (React Native 0.88), dernière stable au 2026-12-19 | à créer (D-015, D-065) |
| Mobile | Uniwind + Tailwind CSS 4 | dernière version compatible SDK 58 | à créer. Uniwind n'accepte que Tailwind 4 et ne tourne pas dans Expo Go : *development build* obligatoire |
| Mobile | Expo Router, `expo-secure-store`, TanStack Query, i18next | versions du SDK 58 | à créer (D-065) |

## 3. Organisation du monorepo

```text
ESSAI_RUST_WITH_NITRO/
  Cargo.toml                 workspace Cargo (apps/backend)
  package.json               workspace Bun (D-060) : apps/backend, apps/mobile, packages/*
  docker-compose.yml         PostgreSQL 18 sur 127.0.0.1:5433
  docs/                      ce dossier (00 à 09)
  apps/
    backend/                 Laravel Rust + front Vue (pages dans les modules)
    mobile/                  Expo (Expo Router, Uniwind)
  packages/
    contracts/               @app/contracts : types générés depuis Rust (D-025)
    i18n/                    @app/i18n : fr.json / en.json, partagés web + mobile (D-064)
    tokens/                  @app/tokens : theme.css (Tailwind v4 @theme, sombre/clair), partagé (D-064)
```

Comme **Vue (Tailwind 4) et Uniwind (Tailwind 4)** lisent le même format, `packages/tokens/theme.css` est la seule source des couleurs, rayons et polices de la maquette (accent `#FF1616`, Urbanist).

## 4. Modules du back-end

### 4.1 Liste

| Module | Responsabilité | État |
|---|---|---|
| `core` | Branchement des routes des modules (D-095), contrats transverses (`Authorizer`, `TeamDirectory`, `AuditLog`, `SettingsReader`), type `Scope`, **menu** (`NavItem`, prop `navigation`, D-096), résolution des pages, site vitrine `/` (D-097), coque connectée, page Error, composants Inertia | existe (étape C), à étendre |
| `auth` | Identité : `User`, connexion web et API, jetons, **rôles et droits en base** (D-021), 2FA, SSO, invitations, réinitialisation | existe (étape D), à étendre |
| `users` | Liste et fiche utilisateur, invitation (écrans), import, suspension, sessions, impersonation | existe (étape E) ; l'admin des rôles **part dans `rbac`** (D-063) |
| `teams` | Équipes, membres, rôle par défaut. Implémente `TeamDirectory` | nouveau |
| `rbac` | Écrans et actions des rôles : éditeur, portées, comparaison, demandes d'accès | nouveau (reprend une partie de `users`) |
| `audit` | Table du journal, implémentation de `AuditLog`, écran, export CSV | nouveau |
| `settings` | Paramètres, référentiels, champs personnalisés. Implémente `SettingsReader` | nouveau |
| `integrations` | Configuration SMTP, SMS, Teams, Slack ; adaptateurs de canaux (réels ou simulés, D-043) ; clés API ; webhooks | nouveau |
| `notifications` | Notifications dans l'app, préférences par événement, envoi par canal via `integrations` | nouveau |
| `blog` | Module d'essai (étape F), porté en Vue comme référence, **retiré à la clôture de la v1** (D-098) | existe, à retirer en T8-05 |

### 4.2 Dépendances autorisées

`auth` n'importe que `core` (D-020). Pourtant, le calcul des droits effectifs a besoin des équipes (RG-05) et chaque action écrit dans l'audit (RG-18). On reprend donc le procédé du contrat `Authorizer` (étape D) : **le besoin est déclaré par un trait dans `core`, un module l'implémente, et le conteneur l'injecte** (D-062).

| Module | Peut importer | Implémente (contrat de `core`) |
|---|---|---|
| `core` | rien | — |
| `auth` | `core` | `Authorizer` |
| `settings` | `core`, `auth` | `SettingsReader` |
| `audit` | `core`, `auth` | `AuditLog` |
| `teams` | `core`, `auth`, `settings` | `TeamDirectory` |
| `integrations` | `core`, `auth`, `settings` | — |
| `notifications` | `core`, `auth`, `settings`, `integrations` | — |
| `users` | `core`, `auth`, `settings`, `teams` | — |
| `rbac` | `core`, `auth`, `users`, `teams` | — |
| `blog` | `core`, `auth` | — |
| `bootstrap/` | tout | — |

Le test d'architecture (`tests/bootstrap`) lit les `use crate::modules::…` de chaque module et échoue sur toute dépendance absente de ce tableau.

### 4.3 Forme d'un module

Elle ne change pas par rapport à `ARCHITECTURE.md` §3, sauf les pages, qui deviennent des fichiers `.vue` (D-022 modifiée par D-013) :

```text
src/modules/<m>/
  mod.rs  provider.rs  contracts.rs  navigation.rs (si le module a une entrée de menu, D-096)
  routes/  mod.rs  site.rs  app.rs  api.rs      ← exactement ces trois fichiers (D-095)
  controllers/  validators/  policies/  actions/  queries/  transformers/
  models/  events/  listeners/  jobs/  enums/ (capabilities.rs, audit_codes.rs)
  database/{migrations,seeders}/
  ui/{pages,components}/*.vue
```

### 4.4 Routes : trois fichiers par module (D-095, D-097)

| Fichier | Zone | Protection posée par `core` | Groupes nommés à l'intérieur |
|---|---|---|---|
| `routes/site.rs` | **site** : visible sans connexion | aucune | `invites(r, …)` : pages réservées aux invités (connexion…), un connecté est renvoyé vers son espace |
| `routes/app.rs` | **app** et **admin** : connexion obligatoire | session (`Authenticate`) | `admin(r, …)` : préfixe `/admin` + droit `admin.access` |
| `routes/api.rs` | **api** : `/api/v1` | aucune | `protege(r, …)` : jeton exigé (fourni par `auth`, que tout module peut importer) |

```text
provider.rs :  core::routing::modules(app, routes::site, routes::app, routes::api)

core   site.rs  /  (vitrine, S00)                 app.rs  /app (S09) · admin: /admin (S10)          api.rs  /version
auth   site.rs  invites: /login, /forgot-password, /reset-password/{jeton}, /two-factor-challenge
                app.rs  /logout, /two-factor/setup, /account (S60)          api.rs  /auth/login · protege: /me, /auth/logout
users  site.rs  /invitations/{jeton}              app.rs  admin: /admin/users…, /admin/roles… · /impersonation
blog   site.rs  (vide)                            app.rs  /blog · admin: /admin/blog…               api.rs  (vide)
```

Après connexion, l'utilisateur va vers `/admin` s'il a `admin.access`, sinon vers `/app`. `bootstrap/routes` ne garde que les deux 404 (web et API). Un test d'architecture vérifie que chaque module a ses trois fichiers, et aucun autre fichier dans `routes/`.

### 4.5 Menu de la barre latérale (D-094, D-096)

```text
modules/<m>/navigation.rs                     core::navigation                         Vue (coque) / mobile
NavItem { module, libelle (clé i18n),    ──▶  1. retire : module désactivé (RG-20),  ──▶ prop partagée
  icone (Lucide), route, droit,                  droit absent (FR-106)                   navigation = {
  ajoute_le (date), onglets: [NavTab…] }      2. trie : navigation.order (D-100),         barre: [≤ 5],
                                                 puis ajoute_le, du plus récent  
                                              3. découpe : 5 dans la barre,                 autres: [...] }
                                                 le reste dans « Autres modules » (M07)
```

Accueil et l'icône ⋯ (`circle-ellipsis`) sont fixes. ⋯ n'apparaît que si `autres` n'est pas vide et s'allume quand la page ouverte appartient à un module de `autres`. Les onglets d'un module (`NavTab` : libellé, route, droit) s'affichent dans l'en-tête de ses pages.

**Ordre de l'organisation (D-100)** : l'étape 2 suit la clé `navigation.order` (liste de clés de modules, réglée dans S74) ; les modules absents de la liste se placent ensuite, du plus récent au plus ancien ; les clés inconnues, désactivées ou sans droit sont ignorées. S74 envoie l'ordre avec l'activation des modules dans le même enregistrement (`PUT /admin/settings/modules`, module `settings`, `routes/app.rs`, audit `setting.updated`). Glisser-déposer avec `vuedraggable` (Sortable) et boutons ↑ ↓ pour le clavier.

### 4.6 Widgets de l'accueil (D-101)

```text
modules/<m>/widgets.rs                        core::widgets                            Vue (S09, S10)
Widget { cle, libelle (clé i18n),      ──▶  1. lit home.layout.admin | .app      ──▶  prop accueil =
  tailles [1|2|4], droit, zones,              (défaut déclaré par le code)              [{widget, taille}]
  source (fn de données) }                 2. retire : module inactif (RG-20),       + une prop différée
                                              droit absent (FR-106)                     par widget (données)
```

S79 (Paramètres › Accueil, module `settings`) lit le catalogue de `core::widgets` et enregistre la disposition (`PUT /admin/settings/home/{zone}`, `zone ∈ {admin, app}`, validée contre le catalogue : clé connue, taille permise, zone permise ; audit `setting.updated`). Chaque widget est affiché par le composant générique de son type (D-102), avec ses états chargement, vide et erreur (E01, E02, E04). La grille a 4 colonnes au-dessus de 1280 px, 2 colonnes en dessous, 1 sous 768 px.

**Garde-fous (D-102)** : `Widget.type ∈ {Indicateur, Liste, Barres}`, rendus par trois composants génériques de `core/ui/widgets` (`WidgetIndicateur`, `WidgetListe`, `WidgetBarres`) ; la fonction de données d'un widget renvoie le contrat de son type (`IndicateurData {valeur, evolution, lien}`, `ListeData {lignes ≤ 5, voir_tout}`, `BarresData {series, legende}`), exporté dans `contracts.rs`. Aucun composant propre à un module, aucun réglage par widget. Catalogue v1 : `users.active`, `users.invited`, `users.suspended`, `security.without_2fa`, `core.todo` (À traiter), `audit.recent`, `rbac.users_by_role`, `auth.logins_7d` (zone admin), et `core.shortcuts` « Mes raccourcis » (zones admin et membre, D-103), seul widget de la disposition membre par défaut.

## 5. Mécanismes transverses

### 5.1 Droits et portées (RG-04 à RG-06, D-032)

- **Déclaration** : chaque module déclare ses droits dans `enums/capabilities.rs` (`users.view`, `users.invite`…), ainsi que les portées qui ont un sens pour chacun. Par exemple, `settings.update` n'admet que `tout`. Le `CapabilityCatalog` les rassemble au démarrage, ce qui donne CA-18 sans migration.
- **Stockage** : `role_capability(role_id, capability TEXT, scope TEXT CHECK IN ('own','team','all'))`.
- **Calcul** : `Authorizer::effective(user)` assemble une fois par requête (NFR-02) les rôles directs, les rôles par défaut des équipes (via `TeamDirectory`) et les droits de chaque rôle. Le résultat `HashMap<Capability, Scope>` est gardé dans le contexte de la requête.
- **Vérification** : une policy demande `authorizer.scope(user, cap) -> Option<Scope>`. `None` donne un 403.
  - Avec `own`, la cible doit appartenir à l'utilisateur.
  - Avec `team`, son propriétaire doit faire partie de `TeamDirectory::visible_user_ids(user)`.
- **Listes** : une query reçoit la portée et ajoute la condition SQL correspondante (jointure sur `team_user`). On ne filtre jamais en mémoire.
- **Front** : la prop partagée `authz` donne au client la carte des droits pour masquer les actions (FR-106). Ce n'est qu'un confort : le serveur décide toujours.

### 5.2 Audit (RG-18, CA-20)

- Chaque module déclare ses codes dans `enums/audit_codes.rs`. Leur union forme la **liste fermée** de 05.
- **L'action écrit l'entrée d'audit dans sa propre transaction** (`db::transaction`), via le contrat `AuditLog`. Ce n'est pas un événement : soit l'entrée et la mutation sont toutes deux écrites, soit aucune (D-061, précise D-024).
- `before` et `after` sont en JSONB. Les champs secrets (mots de passe, secrets, jetons) sont remplacés par `"***"` avant l'écriture.
- Contrôle de CA-20 : un test énumère les routes qui modifient, les appelle avec des données valides, puis compte les entrées créées.

### 5.3 Effets de bord et queue (D-024, D-026, NFR-08)

- Le driver est `database` (`QUEUE_CONNECTION=database`, tables `jobs` et `failed_jobs` déjà créées par `core`). Le worker se lance avec `cargo run -- queue:work`, déjà prévu par `npm run dev:queue`. En test, c'est le driver `sync` (D-067).
- Chaîne : action → `dispatch` d'un événement → listener → job. Un `dispatch` fait dans une transaction n'est poussé qu'après le commit (doc `queues.md`).
- Jobs : `SendMail`, `SendSms`, `PostTeamsMessage`, `PostSlackMessage`, `DeliverWebhook`, `NotifyUser`. Chacun fait **5 tentatives** avec un délai croissant (1, 5, 15, 60 min). Après le dernier échec, le job passe dans `failed_jobs`, puis une notification est envoyée aux détenteurs de `integrations.manage`.
- Planificateur (`#[schedule::tasks]`) : `ExpireInvitations` et `LiftExpiredSuspensions` toutes les heures, et `PruneExpiredSessions` chaque jour (05 §3.2).

### 5.4 Langues (D-035, D-036, NFR-04)

- Le serveur ne renvoie **que des clés** : `.message("core.validation.required")` sur les règles, et des clés dans les erreurs JSON, les flashs, les refus et les notifications. Une clé a au moins trois segments (`<module>.<objet>.<élément>`) ; les règles communes vivent sous `core.validation.*`.
- **Valeurs** : une clé porte ses valeurs comme une requête d'URL, `users.user.created?name=Nina` ou `core.validation.max_length?max=255`. Côté Rust, `core::i18n::message(clé, &[("name", &nom)])` les encode ; dans une règle, on écrit le littéral `"core.validation.max_length?max=:max"` et Laravel remplace `:max`. Côté front, `parseMessage` et `translate` de `@app/i18n` les décodent ; en Vue, `useTranslate().tr(message)` passe par vue-i18n (`{max}` dans le texte traduit).
- `packages/i18n/{fr,en}.json` sont organisés par module (`users.*`, `teams.*`…). Le web les lit avec `vue-i18n`, le mobile avec `i18next`.
- La prop partagée `locale` est la préférence de l'utilisateur ; sans elle, c'est la langue par défaut de l'organisation (RG-21).
- Test `i18n` (`bun run i18n`, lancé par `bun run check`) : toute clé employée dans le code Rust, `.vue` ou `.tsx` existe dans les deux fichiers, les deux fichiers ont exactement les mêmes clés, et aucun texte n'emploie la syntaxe réservée de vue-i18n (`@`, `|`, `$`).
- En attendant `users.locale` (T3-05) et `general.default_locale`, la langue vit dans le cookie `locale` (comme le thème), changée par `PUT /preferences/locale`, ouverte aux invités. Les props partagées `locale` et `locales` (les choix de la bascule FR / EN, D-105) en viennent.
- Les messages déjà écrits en français (étapes E et F) sont convertis pendant le portage (07 §6).

### 5.5 Thèmes (D-037)

- `packages/tokens/theme.css` déclare les variables Tailwind v4 (`@theme`) pour le thème sombre (par défaut), et leur surcharge pour le clair (`[data-theme="light"]`).
- **Web** : l'attribut `data-theme` est posé sur `<html>` par la vue racine `app.html` à partir d'un cookie de préférence, pour éviter le flash au chargement. Il est ensuite mis à jour à chaque changement de préférence.
- **Mobile** : thèmes Uniwind construits à partir des mêmes variables. La préférence vient du profil, et `system` suit le réglage d'Android.

### 5.6 Authentification

| Sujet | Choix |
|---|---|
| Web | Session (`SESSION_DRIVER=database`, table `sessions` du module auth). Régénérée à la connexion, expirée après inactivité (D-058). |
| API / mobile | Jeton d'accès (étape D) en `Authorization: Bearer`, conservé sous forme d'empreinte. Révoqué à la déconnexion et à la suspension. |
| Tentatives | Limiteur natif (`rate-limiting.md`) : 5 essais par minute, par e-mail et par IP (D-059). |
| 2FA | `totp-rs` (D-053). Secret chiffré avec l'*encrypter* de Laravel Rust (`encryption.md`), 10 codes de secours stockés en empreinte. Après le mot de passe, la session est marquée `two_factor_pending` : seule la route du code est ouverte. Un middleware `EnsureTwoFactorEnrolled` applique RG-17. |
| SSO web | `laravel::auth::social` (Google, Microsoft), callback `/auth/{provider}/callback`. L'adresse renvoyée par le fournisseur doit correspondre à un utilisateur existant ou invité (SEC-10). |
| SSO mobile | Le navigateur système (`expo-web-browser`) ouvre `/auth/{provider}/redirect?mobile=1`. Au retour, le serveur crée un **code à usage unique (60 s)** et redirige vers `nitro://auth?code=…`. L'app échange ce code contre un jeton sur `/api/v1/auth/exchange` (D-066). |
| Invitation | Jeton aléatoire stocké en empreinte, lien `/invitations/{token}`, expiration réglable (D-050). |
| Impersonation | Mécanisme de l'étape E (`impersonator_id` en session), avec en plus les règles de SEC-13 et deux codes d'audit (début, fin). |

### 5.7 Intégrations

- Trait `Channel` dans `integrations`, avec une implémentation par canal : `SmtpChannel` (réel, mailer de Laravel Rust ; driver `log` en local), et `SmsChannel`, `TeamsChannel`, `SlackChannel` en version **simulée** en v1 (ils écrivent dans le log et dans une table `channel_outbox` consultable, D-043).
- Configuration en JSONB chiffré. Le bouton « Tester » envoie un vrai job et affiche le résultat (00 §6.6).
- **Webhooks** : corps JSON `{event, occurred_at, data}`, en-tête `Nitro-Signature: t=<horodatage>,v1=<HMAC-SHA256(secret, t + "." + corps)>` (SEC-11), délai d'attente de 10 s, réessais du §5.3.
- **Clés API** : préfixe visible `nk_` suivi de 8 caractères, puis le secret. L'empreinte SHA-256 est stockée. Une clé reçoit un ensemble de droits, tous de portée `all`, et chaque appel est audité avec la clé comme acteur.

### 5.8 Fichiers

Le logo de l'organisation et les images du blog sont stockés sur le disque `public`, comme le blog le fait déjà. Seuls PNG, JPEG, SVG (nettoyé) et WebP sont acceptés, 2 Mo au maximum. Les fichiers d'import CSV sont lus en mémoire et ne sont pas conservés (D-057).

### 5.9 Erreurs

- **Web** : les erreurs de validation passent par Inertia (`errors` en clés de traduction). 403 et 404 utilisent la page `Error` de `core` ; le 403 propose la demande d'accès.
- **API** : `{"error": {"key": "auth.suspended", "code": "ERR-012", "fields": {"email": ["validation.email.taken"]}}}`. Le catalogue ERR-nnn est dans 05.

## 6. API mobile (`/api/v1`)

Elle est versionnée par préfixe (D-069). Les types de réponse viennent de `contracts.rs`, et la pagination suit le format `{data, meta: {page, per_page, total}}`.

| Groupe | Routes (périmètre D-054, modifié par D-104) | FR |
|---|---|---|
| Auth | `POST auth/login` (`phone` + `password`, D-106), `POST auth/two-factor`, `POST auth/forgot-password`, `GET auth/{provider}/redirect`, `POST auth/exchange`, `POST auth/logout` | FR-001 à 004, 007, 013 |
| Moi | `GET me` (profil, droits, préférences, `navigation` : onglets de l'app, D-105), `PATCH me`, `PATCH me/preferences`, `PUT me/password` | FR-009, 011, 012 |
| Accueil | `GET me/home` (notifications non lues, sécurité du compte) | FR-111 |
| Notifications | `GET notifications`, `POST notifications/{id}/read` | FR-101 |
| Accès | `POST access-requests` | FR-103 |
| Version | `GET version` (existe) | — |

## 7. Front web (Vue)

- Point d'entrée `resources/js/app.ts` : `createInertiaApp` avec un `resolve` qui cherche dans `import.meta.glob('/src/modules/*/ui/pages/**/*.vue')`. On garde le procédé `page_entry` de l'étape C.
- `core/ui` contient la coque `ShellLayout` (barre latérale de D-096, topbar, onglets de module) utilisée par les zones app et admin, le gabarit `SiteLayout` (vitrine et écrans d'authentification en deux panneaux), ainsi que les enveloppes Inertia `Form`, `Field`, `DataTable`, `SaveBar`, `ConfirmDialog` et les composables `useCan()`, `useLocale()`, `useTheme()`.
- `packages/ui` (`@app/ui`, D-107) contient les composants de base de la maquette : atomes et molécules sur Reka UI, sans texte en dur ni logique ni appel au serveur. Leurs noms reprennent ceux de la maquette (`Atoms/Button` donne `BaseButton`, etc.) pour garder le lien avec 04. On les importe par `import { BaseButton } from '@app/ui'` ; Tailwind lit le paquet par un `@source` de `resources/css/shell.css`.
- Types : `import type { PropsOf } from '@contracts'`, déjà en place depuis l'étape G, réutilisé tel quel en Vue (`defineProps<PropsOf<'users/index'>>()`).
- Vérification : `vue-tsc --noEmit` remplace `tsc --noEmit` dans `types:check`.
- **Portage (D-017)** : module par module (core, auth, users, blog). React et ses dépendances ont été retirés à la fin du portage (`@inertiajs/react`, `@vitejs/plugin-react`, `@tiptap/react`, fait le 2026-12-24). Le blog sera retiré à la clôture (D-098) ; `@tiptap/vue-3` part avec lui si aucun autre module ne l'utilise.

## 8. Mobile (Expo)

```text
apps/mobile/
  app.json                    schéma de lien profond `nitro`, Android uniquement
  metro.config.js             withUniwindConfig(...)
  global.css                  @import 'tailwindcss'; @import 'uniwind'; @import '@app/tokens/theme.css';
  app/
    _layout.tsx               fournisseurs : thème, i18n, QueryClient, session
    (auth)/login.tsx  two-factor.tsx  forgot-password.tsx
    (app)/_layout.tsx         onglets lus dans `navigation` (D-105) : Accueil, Notifications, Moi
    (app)/users/index.tsx  users/[id].tsx  teams/index.tsx  teams/[id].tsx
    (app)/notifications.tsx  me/index.tsx  me/preferences.tsx
    forbidden.tsx             403 + demande d'accès
  src/api/client.ts           fetch typé (@app/contracts), Bearer, gestion du 401
  src/auth/session.ts         expo-secure-store (SEC-14)
```

Lancement en *development build* (`bunx expo run:android`), sur l'émulateur déjà installé à l'étape 6 de `SETUP.md`. La première tâche mobile est un **écran de démonstration Uniwind + thèmes + i18n**, validé avant tout le reste (risque de 01 §10).

## 9. Tests et qualité

| Contrôle | Outil | Où |
|---|---|---|
| Tests serveur par module | `#[laravel::test]` | `tests/<module>/main.rs` |
| Dépendances entre modules | test d'architecture (§4.2) | `tests/bootstrap` |
| Contrats à jour | test de fraîcheur (étape G) | `tests/bootstrap` |
| Une entrée d'audit par mutation | CA-20 | `tests/audit` |
| Pages existantes (remplace le contrôle de Laravel) | test maison (D-022) | `tests/bootstrap` |
| Clés de traduction | test i18n (§5.4) | `tests/bootstrap` |
| Types web | `vue-tsc --noEmit` | `apps/backend` |
| Types mobile | `tsc --noEmit` | `apps/mobile` |
| Couverture des identifiants (FR, CA → test) | script, mots entiers (D-004) | `docs/` (dans 06) |

## 10. Configuration (`.env` de `apps/backend`)

| Clé | Valeur locale |
|---|---|
| `DB_CONNECTION`, `DB_HOST`, `DB_PORT`, `DB_DATABASE` | `pgsql`, `127.0.0.1`, `5433`, base du projet |
| `SESSION_DRIVER` | `database` |
| `QUEUE_CONNECTION` | `database` |
| `MAIL_MAILER` | `log` en local, `smtp` sinon (les valeurs saisies dans Paramètres › Intégrations prennent le dessus) |
| `GOOGLE_CLIENT_ID/SECRET`, `MICROSOFT_CLIENT_ID/SECRET` | facultatives en local |
| `APP_KEY` | clé de chiffrement (secrets 2FA, intégrations, webhooks). Sa rotation suit `encryption.md` |
| `MOBILE_DEEP_LINK` | `nitro://auth` |

## 11. Décisions introduites par ce document

D-060 à D-069, validées le 2026-12-19 :

| Id | Objet |
|---|---|
| D-060 | Workspace Bun à la racine. `apps/backend` passe de npm à Bun (fin de `package-lock.json`) |
| D-061 | Audit écrit dans la transaction de l'action, pas par événement |
| D-062 | Les besoins de `auth` envers les autres modules passent par des traits de `core` (`TeamDirectory`, `AuditLog`, `SettingsReader`) |
| D-063 | Nouveaux modules `teams`, `rbac`, `audit`, `settings`, `integrations`, `notifications` ; l'admin des rôles quitte `users` pour `rbac` |
| D-064 | Paquets partagés `@app/i18n` et `@app/tokens` |
| D-065 | Mobile : Expo SDK 58, Expo Router, TanStack Query, i18next, expo-secure-store, Uniwind figé à la création |
| D-066 | SSO mobile par navigateur système, lien profond et code à usage unique |
| D-067 | Queue `database`, 5 tentatives avec délai croissant, `sync` en test |
| D-068 | Web : `vue-i18n`, `@tiptap/vue-3`, `vue-tsc` |
| D-069 | API mobile versionnée `/api/v1`, erreurs JSON `{error: {key, code, fields}}` |

La v0.3 applique D-095 (§4.4), D-096 et D-094 (§4.5), D-097 (zones) et D-098 (blog).
