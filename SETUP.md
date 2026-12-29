# Installation des prérequis (Windows)

Objectif : préparer la machine pour le monorepo **Laravel Rust + Vue (web) + React Native / Expo (mobile)** (cible mobile : **Android uniquement**, iOS impossible sous Windows). Le dossier de conception est dans `docs/` ; NitroUI, prévu au départ, a été remplacé le 19/12/2026 (D-014).

Règles :
- Fais les étapes **dans l'ordre** : certaines dépendent des précédentes.
- Après chaque installation, **ferme et rouvre le terminal** pour recharger le PATH.
- Lance la commande « Vérifier » de chaque étape. Si elle échoue, ne passe pas à l'étape suivante : envoie-moi la sortie.

---

## Étape 1 : Visual Studio Build Tools (compilateur C++)

Rust en a besoin sous Windows pour l'édition de liens (linker MSVC).

```powershell
winget install Microsoft.VisualStudio.2022.BuildTools --override "--wait --passive --add Microsoft.VisualStudio.Workload.VCTools --includeRecommended"
```

Durée : 10 à 20 minutes, environ 5 Go. Redémarre Windows si l'installeur le demande.

**Vérifier :**
```powershell
& "${env:ProgramFiles(x86)}\Microsoft Visual Studio\Installer\vswhere.exe" -products * -requires Microsoft.VisualStudio.Component.VC.Tools.x86.x64 -property displayName
```
Attendu : une ligne du type `Visual Studio Build Tools 2022`.

- [ ] Étape 1 OK

---

## Étape 2 : Rust (rustup, cargo, rustc ≥ 1.99)

```powershell
winget install Rustlang.Rustup
```
Puis, **dans un nouveau terminal** :
```powershell
rustup default stable
rustup update
```

**Vérifier :**
```powershell
rustc --version
cargo --version
```
Attendu : `rustc 1.99.x` ou plus récent.

- [ ] Étape 2 OK

---

## Étape 3 : Bun (≥ 1.4)

Bun est imposé par NitroUI et NitroWind.

```powershell
powershell -c "irm bun.sh/install.ps1 | iex"
```

**Vérifier :**
```powershell
bun --version
```
Attendu : `1.4.x` ou plus récent.

- [ ] Étape 3 OK

---

## Étape 4 : CLI `laravel` (sert une seule fois)

⚠️ Ce n'est **pas** l'installeur Composer `laravel/installer`, qui ne gère que PHP. Laravel Rust a son propre CLI.

Retire d'abord l'ancien installeur pour éviter le conflit de commande `laravel` :
```powershell
composer global remove laravel/installer
```
Installe ensuite le nouveau CLI (installation dans `%USERPROFILE%\.laravel\bin`, ajouté au PATH) :
```powershell
powershell -ExecutionPolicy Bypass -c "irm https://laravel.com/install.ps1 | iex"
```

**Vérifier** (nouveau terminal) :
```powershell
Get-Command laravel -All
laravel --version
```
Attendu : une seule ligne pointant vers `.laravel\bin`, et une version qui commence par `Laravel CLI`. Si l'ancien installeur Composer ou Herd apparaît encore, remonte `%USERPROFILE%\.laravel\bin` en tête du `Path` utilisateur.

- [ ] Étape 4 OK

---

## Étape 5 : JDK 17

Le JDK sert au build Android (Gradle).

```powershell
winget install Microsoft.OpenJDK.17
```

**Vérifier :**
```powershell
java -version
```
Attendu : `openjdk version "17.x"`.

- [ ] Étape 5 OK

---

## Étape 6 : Android Studio, SDK et émulateur

```powershell
winget install Google.AndroidStudio
```

Ensuite, dans Android Studio :
1. Au premier lancement, suis l'assistant avec l'installation **Standard**. Il installe le SDK dans `%LOCALAPPDATA%\Android\Sdk`.
2. Ouvre **More Actions → SDK Manager → SDK Tools**. Coche *Android SDK Platform-Tools*, *Android SDK Command-line Tools* et *Android Emulator*.
3. Ouvre **More Actions → Virtual Device Manager → Create device**. Choisis un Pixel récent avec une image système x86_64 récente.

Définis ensuite les variables d'environnement :
```powershell
[Environment]::SetEnvironmentVariable("ANDROID_HOME", "$env:LOCALAPPDATA\Android\Sdk", "User")
$p = [Environment]::GetEnvironmentVariable("Path", "User")
[Environment]::SetEnvironmentVariable("Path", "$p;$env:LOCALAPPDATA\Android\Sdk\platform-tools;$env:LOCALAPPDATA\Android\Sdk\emulator", "User")
```

**Vérifier** (dans un nouveau terminal, avec l'émulateur démarré) :
```powershell
$env:ANDROID_HOME
adb --version
adb devices
```
Attendu : un chemin vers le SDK, puis une ligne `emulator-5554   device`.

- [ ] Étape 6 OK

---

## Étape 7 : vérification globale

```powershell
foreach ($c in 'rustc','cargo','bun','laravel','java','adb','php','composer','node','git') {
  $p = Get-Command $c -ErrorAction SilentlyContinue
  if ($p) { "{0,-9} OK" -f $c } else { "{0,-9} ABSENT" -f $c }
}
```
Tout doit afficher `OK`. Dis-moi ensuite « prérequis faits » et je revérifie de mon côté.

- [ ] Étape 7 OK

---

> ✅ **Prérequis 1 à 7 validés le 05/12/2026** : Build Tools 2022, Rust 1.100.1, Bun 1.4.5, Laravel CLI 0.5.1, OpenJDK 17.0.21, SDK Android (API 37), émulateur `Medium_Phone_API_37.0`. Docker 29.9 et Compose v5.6 sont aussi en place.

---

# Construction du projet

> **Reprise de zéro le 06/12/2026.** La première version (étapes A à I : API, contracts, client TS, app mobile) est sauvegardée dans `C:\Users\Hp\Desktop\MZ Groupe\ESSAI_RUST_WITH_NITRO_sauvegarde_2026-12-06\`, sans les dossiers de build (233 fichiers, empreintes vérifiées). La base PostgreSQL a été supprimée (`docker compose down -v`).

Toutes les commandes partent de la racine du projet, sauf mention contraire :
`C:\Users\Hp\Desktop\MZ Groupe\ESSAI_RUST_WITH_NITRO`

Écarts avec le document d'origine, à garder en tête :
- L'app Laravel Rust s'appelle **`backend`** (dossier `apps/backend`, paquet Rust `backend`). La bibliothèque générée reste `app`.
- `laravel-rust` est en **0.2**, pas 0.1.
- Pas de `git init` pour l'instant : une suppression est donc définitive.
- La documentation exacte de la version installée se trouve ici :
  `%USERPROFILE%\.cargo\registry\src\index.crates.io-1949cf8c6b5b557f\laravel-rust-0.2.0\docs\`

---

## Étape A : squelette du monorepo

```powershell
mkdir apps, crates, packages
```

Crée un fichier `.gitignore` à la racine. Il servira le jour où on fera `git init` :
```gitignore
target/
node_modules/
.env
*.sqlite
storage/app/
.DS_Store
```

**Vérifier :**
```powershell
Get-ChildItem -Force | Select Name
```
Attendu : `apps`, `crates`, `packages`, `.gitignore`, plus `SETUP.md` et le document d'origine.

- [x] Étape A OK (06/12/2026) : `apps`, `crates`, `packages` vides, et `.gitignore` conforme

---

## Étape B : générer l'app Laravel Rust `backend`

```powershell
cd apps
laravel new backend --rust
```

**Vérifier :**
```powershell
cd backend
Test-Path .git                # attendu : False (le monorepo n'est pas un dépôt git)
Select-String -Path Cargo.toml -Pattern '^name'
cargo build
```
Attendu : `Cargo.toml` contient `name = "backend"` et `name = "app"` (section `[lib]`), et `cargo build` se termine sans erreur. La première compilation prend plusieurs minutes.

- [x] Étape B OK (06/12/2026) : `apps/backend` généré (front React), pas de `.git`, paquet `backend`, lib `app`, `laravel-rust` 0.2 (`database-postgres`, `redis`, `sqs`), `cargo build` OK

---

## Étape B2 : PostgreSQL avec Docker

> ⚠️ Le port **5432 est déjà pris** par le PostgreSQL d'un autre projet (`agrements-postgres-1`). On ne le touche pas : notre conteneur écoute sur **5433**.

**1.** Crée `docker-compose.yml` à la racine du monorepo :
```yaml
name: todo-monorepo

services:
  postgres:
    image: postgres:18
    environment:
      POSTGRES_USER: laravel
      POSTGRES_PASSWORD: secret
      POSTGRES_DB: laravel
    ports:
      - "127.0.0.1:5433:5432"
    volumes:
      - pgdata:/var/lib/postgresql   # chemin recommandé à partir de postgres 18
    healthcheck:
      test: ["CMD-SHELL", "pg_isready -U laravel -d laravel"]
      interval: 5s
      timeout: 3s
      retries: 10

volumes:
  pgdata:
```

**2.** Démarre le conteneur :
```powershell
docker compose up -d
docker compose ps
```
Attendu : `todo-monorepo-postgres-1` est `Up (healthy)`, avec `127.0.0.1:5433->5432/tcp`.

**3.** Dans `apps/backend/.env`, remplace la ligne `DATABASE_URL` :
```ini
DB_CONNECTION=postgres
DATABASE_URL=postgres://laravel:secret@127.0.0.1:5433/laravel
```
Ne touche pas à `apps/backend/Cargo.toml` : la feature `database-postgres` y est déjà.

**4.** Migre puis lance l'app, depuis `apps/backend` :
```powershell
cd apps\backend
laravel migrate
laravel dev
```
Attendu : `migrate` crée les tables `users`, `sessions`, `cache` et `jobs`, et http://127.0.0.1:8000 affiche la page d'accueil. Arrête ensuite le serveur avec `Ctrl+C`.

**Vérifier les tables :**
```powershell
docker compose exec postgres psql -U laravel -d laravel -c "\dt"
```

- [x] Étape B2 OK (06/12/2026) : conteneur `healthy` sur 127.0.0.1:5433, 3 migrations jouées, 9 tables ; `GET /` → 200 (page Inertia `Welcome`), `/api/version` → `{"laravel":"0.2.0"}`

---

## Étape A2 : workspace Cargo à la racine

But : un seul `Cargo.lock` et un seul dossier `target/` pour toutes les crates Rust, plus un raccourci `cargo backend …`.

**1.** Crée `Cargo.toml` **à la racine** :
```toml
[workspace]
resolver = "3"
members = ["apps/backend"]

# Les profils doivent être déclarés à la racine d'un workspace
[profile.dev]
debug = "line-tables-only"

[profile.dev.package."*"]
debug = false
```

**2.** Dans `apps/backend/Cargo.toml`, **supprime** les lignes suivantes, à la fin du fichier, car elles sont maintenant à la racine :
```toml
# Line tables keep panic and backtrace locations while making builds faster and binaries smaller.
[profile.dev]
debug = "line-tables-only"

[profile.dev.package."*"]
debug = false
```
Ne touche pas au reste, en particulier à `[lib] name = "app"`.

**3.** Crée `.cargo/config.toml` **à la racine** (dossier `.cargo`, puis fichier `config.toml`) :
```toml
[build]
build-dir = "{cargo-cache-home}/build/laravel-rust"

[alias]
backend = "run -p backend --"
```
Garde le fichier `apps/backend/.cargo/config.toml` tel quel. Cargo fusionne les deux fichiers.

**4.** Déplace le lockfile à la racine et supprime l'ancien dossier de build, devenu inutile :
```powershell
Move-Item apps\backend\Cargo.lock Cargo.lock
Remove-Item -Recurse -Force apps\backend\target
```

**5. Vérifier.** Lance les commandes depuis `apps\backend`, pour que le `.env` soit trouvé :
```powershell
cd apps\backend
cargo backend route:list
laravel route:list
laravel dev
```
Attendu :
- `cargo backend route:list` recompile (quelques minutes), puis affiche les routes.
- `laravel route:list` affiche les mêmes routes. Cela confirme que le CLI fonctionne dans un workspace.
- `laravel dev` sert http://127.0.0.1:8000 avec la page d'accueil, et http://127.0.0.1:8000/api/version renvoie `{"laravel":"0.2.0"}`. Arrête ensuite le serveur avec `Ctrl+C`.

- [x] Étape A2 OK (06/12/2026) : `Cargo.lock` et `target/` à la racine, plus de `[profile]` ni de `target/` dans `apps/backend` ; `cargo backend route:list` et `laravel route:list` affichent les mêmes 6 routes ; `cargo backend` sert `/` (page `Welcome`) et `/api/version` → `{"laravel":"0.2.0"}`

---

## Étape C : socle `core` (pages dans les modules, zones app + admin)

Le plan et les décisions sont dans `ARCHITECTURE.md` (§3, §4). Le code de cette étape est déjà écrit et compilé : tu n'as qu'à vérifier.

**Ce qui a été supprimé** (exemple généré) :
- `resources/js/pages/Welcome.tsx`, `resources/js/welcome/` (terrain WebGPU), `resources/images/` ;
- `src/http/handlers/` (`welcome.rs`), `example_middleware`, `src/console/inspire.rs`, `tests/welcome.rs` ;
- le plugin `wgslVitePlugin` et les paquets `vgpu` / `@vgpu/wgsl` (`npm install` déjà relancé).

**Ce qui a été ajouté ou changé** :

| Fichier | Rôle |
|---|---|
| `src/modules/mod.rs` | liste des providers, branchée dans `app.rs` par `.with_providers(modules::register)` |
| `src/modules/core/provider.rs`, `routes.rs`, `controllers/home.rs` | `GET /` → page `core/home`, `GET /admin` → page `core/admin/home` |
| `src/modules/core/routing.rs` | groupes de routes `app`, `admin` (préfixe `/admin`), `public_api` ; encore ouverts à tous jusqu'à l'étape D |
| `src/modules/core/authz/mod.rs` | trait `Capability` (`<domaine>.<action>`) et la première : `admin.access` |
| `src/modules/core/ui/layouts/app.tsx`, `admin.tsx` | les deux coques : barre du haut / menu latéral sombre |
| `src/modules/core/ui/pages/home.tsx`, `admin/home.tsx`, `error.tsx` | les pages ; `Error.tsx` a été déplacée ici (`error_page()` → `core/error`) |
| `src/http/middleware/handle_inertia_requests.rs` | props partagées : `name`, `user` (null), `authz` ([]), `flash.status` |
| `resources/views/app.html`, `resources/js/app.tsx` | `core/admin/home` → `src/modules/core/ui/pages/admin/home.tsx` ; `resources/js/pages` n'existe plus |
| `resources/css/app.css`, `tsconfig.json` | Tailwind et TypeScript analysent aussi `src/modules/*/ui` |
| `src/testing.rs` | `assert_module_page` : vérifie le nom de la page **et** son fichier `.tsx` dans le module |
| `tests/core_pages.rs`, `tests/architecture.rs` | les pages des deux zones, la 404, les props partagées ; la règle « `core` n'importe aucun module » |

**Vérifier**, depuis `apps\backend` :
```powershell
cd apps\backend
cargo test
npm run check
laravel route:list
laravel dev
```
Attendu :
- `cargo test` : 7 tests OK (`api`, `architecture` ×2, `core_pages` ×4) ;
- `npm run check` : aucun problème de format, de lint ni de type ;
- `route:list` : `/` → `home::app` et `/admin` → `home::admin`, plus de `welcome::show` ;
- dans le navigateur :
  - http://127.0.0.1:8000 : coque app (barre blanche en haut), titre « Accueil » ;
  - le lien « Administration » mène à `/admin` : coque admin (menu latéral sombre), « Tableau de bord » ;
  - http://127.0.0.1:8000/nimporte-quoi : page d'erreur « 404 | Not Found » avec un lien vers l'accueil.

Arrête ensuite le serveur avec `Ctrl+C`.

- [x] Étape C OK (07/12/2026) : 20 tests OK (avec D), `npm run check` propre, `route:list` sans `welcome::show` ; rendu réel vérifié sur un serveur temporaire (06/12) : `/`, `/admin` et la 404 chargent chacune leur page de module. Depuis D, ces pages demandent une connexion : la vérification au navigateur se fait avec D.

---

## Étape D : module `auth` (connexion, rôles en base, jetons API)

Le code est écrit, compilé et testé. Il te reste à **migrer ta base de dev** et à vérifier.

**Ce qui a été ajouté** :

| Fichier | Rôle |
|---|---|
| `src/modules/auth/models/` | `User` (déplacé depuis `src/models`, + relation `roles`), `Role`, `RoleCapability`, `ApiToken` |
| `src/modules/auth/database/migrations/` | tables `roles`, `role_user`, `role_capability`, `api_tokens` |
| `src/modules/auth/authz.rs` | `grants_for(user)` : rôle `is_super` → tout ; sinon les capabilities de `role_capability` |
| `src/modules/core/authz/mod.rs` | contrat `Authorizer` (implémenté par `auth`) et middleware `require("admin.access")` |
| `src/modules/core/routing.rs` | zone app = session obligatoire ; zone admin = session + `admin.access` ; groupe `guest` |
| `src/modules/auth/guards/api_tokens.rs`, `routing.rs` | guard Bearer et groupe `protected_api` |
| `src/modules/auth/controllers/` | web : `/login`, `/logout` (5 échecs/minute max) ; API : `/api/auth/login`, `/api/me`, `/api/auth/logout` |
| `src/modules/auth/database/seeders/` | rôles `super-admin` et `member`, comptes `admin@example.com` et `member@example.com` (mot de passe `password`) |
| `src/http/middleware/handle_inertia_requests.rs` | props `user` et `authz` remplies (un super-admin reçoit toutes les capabilities) |
| `src/modules/auth/ui/pages/login.tsx`, `core/ui/hooks/use-can.ts`, `core/ui/components/user-menu.tsx` | page de connexion, `useCan('admin.access')`, nom + « Déconnexion » dans les deux coques |
| `tests/auth_web.rs`, `tests/auth_api.rs`, `tests/core_pages.rs` | 17 tests d'accès, de connexion, de jetons et de props |

Dépendances Rust ajoutées : `async-trait` (contrat `Authorizer`), `sha2` et `hex` (hash des jetons).

**1. Migrer et remplir ta base**, depuis `apps\backend` (Docker doit tourner) :
```powershell
cd apps\backend
laravel migrate
laravel db:seed
```
Attendu : 2 migrations jouées (`create_roles_tables`, `create_api_tokens_table`), puis le seeder crée les 2 comptes. Ne relance pas `db:seed` une 2e fois : les emails sont uniques et il échouerait.

**2. Vérifier :**
```powershell
cargo test
npm run check
laravel route:list
laravel dev
```
Attendu :
- `cargo test` : 20 tests OK ;
- `route:list` : `/login`, `/logout`, `/api/auth/login`, `/api/me`, `/api/auth/logout` en plus ;
- dans le navigateur :
  - http://127.0.0.1:8000 renvoie vers `/login` ;
  - connexion avec `member@example.com` / `password` : page d'accueil, **pas** de lien « Administration » ; http://127.0.0.1:8000/admin → page d'erreur 403 ;
  - « Déconnexion », puis connexion avec `admin@example.com` : le lien « Administration » apparaît et `/admin` s'ouvre ; ton nom est en bas du menu latéral.
- l'API, dans un 2e terminal PowerShell pendant que `laravel dev` tourne :
  ```powershell
  $r = Invoke-RestMethod -Method Post http://127.0.0.1:8000/api/auth/login -ContentType application/json -Body '{"email":"admin@example.com","password":"password","device_name":"pc"}'
  Invoke-RestMethod http://127.0.0.1:8000/api/me -Headers @{ Authorization = "Bearer $($r.token)" }
  ```
  Attendu : `user` = Admin, `is_super` = True.

Arrête ensuite le serveur avec `Ctrl+C`.

- [x] Étape D OK (07/12/2026) : migrations jouées (lot 2), rôles `super-admin`/`member` et 2 comptes en base ; 20 tests OK ; Chrome : `/` → `/login`, membre connecté sans lien « Administration » et `/admin` → 403, déconnexion → `/login`, admin → lien visible et `/admin` ouvert (menu latéral, nom affiché), aucune erreur console ; API : login (jeton 64 car.) → `/api/me` (`is_super` = true) → logout 204 → jeton refusé 401, mauvais mot de passe → 422.

---

## Étape E : module `users` (utilisateurs, rôles, impersonation web)

Le code est écrit, compilé et testé (38 tests). Aucune nouvelle migration.

**Ce qui a été ajouté** :

| Fichier | Rôle |
|---|---|
| `src/modules/users/enums/capability.rs` | `users.view`, `users.create`, `users.update`, `users.delete`, `users.impersonate`, `roles.manage` |
| `src/modules/core/authz/mod.rs` → `CapabilityCatalog` | la liste de toutes les capabilities, remplie dans `app.rs` ; l'écran des rôles la reçoit par injection |
| `src/modules/users/policies/` | `UserPolicy` (pas soi-même, pas le dernier super-admin, pas d'impersonation d'un super-admin), `RolePolicy` (rôle super-admin et rôle utilisé non supprimables) |
| `src/modules/users/actions/` | un fichier par cas d'usage : créer / modifier / supprimer un utilisateur ou un rôle, démarrer / arrêter l'impersonation |
| `src/modules/users/controllers/`, `validators/`, `queries/list_users.rs`, `transformers/` | contrôleurs minces ; recherche + pagination (15 par page) |
| `src/modules/users/ui/` | pages `users/{index,create,edit}` et `roles/{index,create,edit}`, formulaires partagés |
| `src/modules/core/ui/components/` | `button`, `confirm-button` (suppression en deux clics, sans boîte de dialogue), `field`, `page-header`, `pagination`, `impersonation-banner` |
| menu admin | « Utilisateurs » (`users.view`) et « Rôles » (`roles.manage`), affichés selon les droits |
| `src/modules/auth/database/seeders/` | peut être relancé ; ajoute le rôle `manager` (`admin.access` + `users.view`) et le compte `manager@example.com` |
| `tests/users_admin.rs`, `users_roles.rs`, `users_impersonation.rs` | 18 tests |

**1. Ajouter le compte de démo `manager`**, depuis `apps\backend` (le seeder ne recrée pas les comptes existants) :
```powershell
cd apps\backend
laravel db:seed
```

**2. Vérifier :**
```powershell
cargo test
npm run check
laravel dev
```
Attendu :
- `cargo test` : 38 tests OK ;
- connecté en **admin** (`admin@example.com`) :
  - le menu admin montre « Utilisateurs » et « Rôles » ;
  - `/admin/users` : 3 comptes, recherche « man » → `manager@example.com` seul ;
  - « Nouvel utilisateur » : un email déjà pris ou un mot de passe vide affichent une erreur sous le champ ; une création réussie revient à la liste avec un message vert ;
  - pas de bouton « Supprimer » ni « Agir en tant que » sur sa propre ligne ;
  - « Agir en tant que » → « Devenir Membre » : bandeau jaune « Admin agit en tant que Membre », plus d'accès à `/admin` ; « Revenir à mon compte » → retour sur la liste en admin ;
  - `/admin/roles` : cocher `users.create` pour le rôle « Gestionnaire », enregistrer ;
- connecté en **manager** (`manager@example.com`) : menu « Utilisateurs » seulement (pas « Rôles »), le bouton « Nouvel utilisateur » apparaît seulement si `users.create` a été coché à l'étape précédente.

Arrête ensuite le serveur avec `Ctrl+C`.

- [x] Étape E OK (07/12/2026) : 38 tests OK ; Chrome en admin : menu « Utilisateurs » + « Rôles », pas d'action sur sa propre ligne, erreurs de validation sous les champs (email pris, mot de passe vide), création → message vert, recherche « VERIF » insensible à la casse, impersonation → bandeau jaune + `/admin` en 403, « Revenir à mon compte » → liste en admin, suppression en deux clics (compte de test supprimé, base remise en l'état), rôles : liste, formulaire groupé par domaine, rôle super-admin sans cases ; aucune erreur console. Non fait : le parcours `manager` (`laravel db:seed` pas relancé), couvert par les tests `users_roles`.

---

## Étape F : module `blog` (articles, auteurs, images, éditeur riche, événement)

Le code est écrit, compilé et testé (55 tests). Une nouvelle migration.

**Règle de publication (choix A)** : un rédacteur (`blog.write`) écrit et modifie **ses brouillons** ; une fois l'article publié, seul un éditeur (`blog.publish`) peut le modifier ou le repasser en brouillon.

**Ce qui a été ajouté** :

| Fichier | Rôle |
|---|---|
| `src/modules/blog/database/migrations/` | tables `authors`, `categories`, `tags`, `posts`, `post_tag` |
| `src/modules/blog/models/` | `Author` (entité à part, `user_id` optionnel et unique : un auteur invité n'a pas de compte), `Post` (`published_at` vide = brouillon), `Category`, `Tag` |
| `src/modules/blog/enums/capability.rs` | `blog.write`, `blog.publish`, `blog.delete`, `blog.taxonomy` |
| `src/modules/blog/policies/` | `BlogRights::update` porte le choix A ; la liste admin s'en sert aussi pour afficher « Modifier » |
| `src/modules/blog/content.rs` | nettoie le HTML de l'éditeur (crate `ammonia`) : pas de script ni d'attribut `on…`, images seulement depuis `/storage/blog/` |
| `src/modules/blog/events.rs`, `listeners.rs` | événement `PostPublished`, émis par l'action « publier » ; le listener écrit une ligne de journal (la queue attend la décision 4) |
| `src/modules/blog/controllers/` | admin : `/admin/blog/posts` (+ `/publication`), `/images`, `/categories`, `/tags`, `/authors` ; app : `/blog`, `/blog/{slug}` |
| `src/modules/blog/ui/components/rich-editor.tsx` | éditeur TipTap : titres, gras, italique, barré, listes, citation, code, lien, image |
| `src/modules/blog/ui/pages/` | articles, catégories/tags (un seul écran), auteurs, et côté lecteurs la liste et la page d'un article |
| images | disque `public` (`storage/app/public/blog/`), servi par Laravel à `/storage/blog/…` ; 2 Mo max, JPEG/PNG/GIF/WebP |
| traduction | messages de validation en français dans **tous** les formulaires (connexion, utilisateurs, rôles, blog) ; Laravel Rust 0.2 n'a pas de réglage de langue, donc chaque règle a son `.message("…")` |
| `src/modules/blog/database/seeders/` | rôles « Rédacteur » et « Éditeur », comptes `redacteur@example.com` et `editeur@example.com` (mot de passe `password`) avec leur profil d'auteur, 2 catégories, 3 tags, 1 article publié et 1 brouillon |
| menus | admin : « Articles », « Catégories », « Tags », « Auteurs » selon les droits ; app : lien « Blog » |
| `tests/blog_posts.rs`, `blog_admin.rs`, `blog_reading.rs` + tests de `content.rs` | 17 tests |

Paquets ajoutés : npm `@tiptap/react`, `@tiptap/pm`, `@tiptap/starter-kit`, `@tiptap/extension-image` (3.35.2) ; crate `ammonia` 4.2.

**1. Migrer et remplir ta base**, depuis `apps\backend` (Docker doit tourner) :
```powershell
cd apps\backend
laravel migrate
laravel db:seed
```
Attendu : 1 migration jouée (`create_blog_tables`), puis le seeder ajoute les rôles, les 2 comptes et le contenu de démo (relançable sans doublon).

**2. Vérifier :**
```powershell
cargo test
npm run check
laravel dev
```
Attendu :
- `cargo test` : 55 tests OK ;
- connecté en **rédacteur** (`redacteur@example.com`) :
  - menu admin « Articles » seulement ; la liste montre « Modifier » sur son brouillon, pas sur l'article publié de l'éditeur ;
  - « Nouvel article » : un titre vide affiche « Le titre est obligatoire. » ; l'éditeur riche met en forme, « Image » envoie une image qui apparaît dans le texte, la couverture s'affiche en aperçu ;
  - pas de bouton « Publier » ;
- connecté en **éditeur** (`editeur@example.com`) :
  - menu « Articles », « Catégories », « Tags », « Auteurs » ;
  - « Publier » sur le brouillon du rédacteur → message vert ; dans le terminal de `laravel dev`, une ligne `Article publié : …` ;
  - l'article publié reste modifiable par l'éditeur ;
- http://127.0.0.1:8000/blog (n'importe quel compte) : les articles publiés seulement ; la page d'un article affiche le texte mis en forme et ses images.

Arrête ensuite le serveur avec `Ctrl+C`.

- [x] Étape F OK (08/12/2026) : migration `create_blog_tables` (lot 3) et seed (5 rôles dont writer/editor, 5 comptes, 2 auteurs reliés, 1 article publié + 1 brouillon) ; 55 tests OK. Chrome en **rédacteur** : menu « Articles » seul, « Modifier » sur son brouillon seulement, pas de « Publier » ; titre et contenu vides → messages en français ; éditeur riche (titre, gras, liste) + image dans le texte + couverture envoyées sur `/storage/blog/` ; brouillon créé ; refus 403 pour modifier l’article publié, publier, supprimer, ouvrir les catégories ; HTML piégé (onmouseover, script, onerror, javascript:, image externe) nettoyé ; faux PNG refusé en français. En **éditeur** : menu complet, publication en deux clics → message vert, page d’édition d’un article publié (couverture, contenu rechargé, « Repasser en brouillon »), catégories, tags, auteurs. **Lecteur** : `/blog` (carte avec couverture), page article mise en forme avec images, brouillon → 404 ; aucune erreur console. Article et images de test supprimés, base remise en l’état. Non vu : la ligne `Article publié : …` du listener dans le terminal de `laravel dev` (couverte par les tests).

---

## Étape G : contrats front ↔ back générés depuis Rust

Le code est écrit, compilé et testé (57 tests). Pas de migration.

**Principe (choix A)** : chaque module décrit ce qu'il envoie et ce qu'il reçoit dans son propre `contracts.rs`, en structs Rust qui dérivent `specta::Type`. Une commande les exporte en TypeScript ; les pages React n'écrivent plus leurs types à la main.

**Ce qui a été ajouté** :

| Fichier | Rôle |
|---|---|
| `src/modules/core/contracts.rs` | trait `PageProps` (une struct de props connaît son composant Inertia), `contracts::render(props)` qui remplace `inertia::render("…", json!)`, `PageOf<T>` (pagination), le collecteur `Contracts` |
| `src/modules/{core,auth,users,blog}/contracts.rs` | les **sorties** : props de chaque page, lignes de liste, réponses JSON de l'API (`IssuedToken`, `Me`, `UploadedImage`) ; chaque module les déclare dans sa fonction `register` |
| validators (`StorePost`, `StoreUser`, `WebLogin`…) | les **formulaires** : ils dérivent aussi `specta::Type`, donc le corps attendu par le serveur est exporté tel quel |
| transformers | rendent ces structs au lieu de `json!` : un champ oublié ou mal typé ne compile plus |
| `src/http/middleware/handle_inertia_requests.rs` | les props partagées deviennent `SharedProps` |
| `src/modules/mod.rs` | `modules::contracts()` assemble tout ; ajoute `Capability` (union des capabilities des modules) et `Pages` (composant → type de props) |
| `src/console/contracts.rs` | **nouvelle commande `laravel contracts:export`** : écrit `packages/contracts/src/generated.ts` |
| `packages/contracts/` | paquet `@app/contracts` : `generated.ts` (ne pas modifier) et `index.ts` (aides `PropsOf<'blog/posts/edit'>`, `FormState<StorePost>`) |
| `tsconfig.json`, `vite.config.ts` | alias `@contracts` vers ce paquet |
| pages et composants React | `PropsOf<'composant'>`, `useForm<FormState<StorePost>>`, `useCan(capability: Capability)` ; les fichiers `ui/types.ts` écrits à la main sont supprimés (`formatDate` passe dans `blog/ui/format.ts`) |
| `tests/contracts.rs` | échoue si `generated.ts` n'est plus à jour (« lance `laravel contracts:export` »), et vérifie que `Capability` et `Pages` sont complets |

Crates ajoutés (versions figées, specta 2 est en release candidate) : `specta` `=2.0.0-rc.28`, `specta-serde` et `specta-typescript` `=0.0.15`.

**Hors G** : les URL des routes typées (style Wayfinder : `posts.edit(id)` au lieu de `/admin/blog/posts/${id}`). Laravel Rust 0.2 n'a rien de prêt ; on pourra les générer plus tard avec la même commande.

**Règle à suivre ensuite** : après avoir changé une struct de `contracts.rs`, un validator ou une capability, lancer `laravel contracts:export`. Sinon `cargo test` échoue, et `npm run types:check` signale les pages à adapter.

**1. Générer les contrats**, depuis `apps\backend` :
```powershell
cd apps\backend
laravel contracts:export
```
Attendu : `Contrats écrits dans …packages\contracts\src\generated.ts`. Le fichier est déjà à jour : la commande le réécrit à l'identique.

**2. Vérifier :**
```powershell
cargo test
npm run types:check
npm run check
laravel dev
```
Attendu :
- `cargo test` : 57 tests OK (dont les 2 de `tests/contracts.rs`) ;
- `types:check` et `check` sans erreur ;
- l'application se comporte **exactement comme après F** (G ne change que les types) : connexion, utilisateurs, rôles, impersonation, articles (liste, création, édition, publication), catégories, tags, auteurs, `/blog` ; aucune erreur dans la console du navigateur.

Arrête ensuite le serveur avec `Ctrl+C`.

- [x] Étape G OK (19/12/2026) : `laravel contracts:export` réécrit `generated.ts` à l'identique (même empreinte SHA-256) ; 57 tests OK ; `types:check` et `check` propres (avec bun, depuis H) ; application contrôlée en HTTP avec H : pages Inertia des modules, connexion web et API. Pas de passage au navigateur.

---

## Étape G2 : alléger `apps/backend` (bootstrap + modules)

Le code est déplacé, compilé et testé. Pas de nouvelle migration : 3 migrations **changent de dossier sans changer de nom**.

**But** : qu'en ouvrant `apps/backend`, on voie un monolithe modulaire et pas un projet Laravel Rust de base. Il n'y a plus que deux endroits pour le code : `src/bootstrap/` (l'assemblage) et `src/modules/` (le métier).

| Avant | Après |
|---|---|
| `src/app.rs` | `src/bootstrap/mod.rs` |
| `src/config/` (cors, database, services) | `src/bootstrap/config/` (cors, database) ; `services.rs` (Sentry, inutilisé) supprimé |
| `src/routes/` (web, api, channels) | `src/bootstrap/routes/` (web, api) ; `channels.rs` supprimé, donc plus de `POST /broadcasting/auth` |
| `src/http/middleware/` | `src/bootstrap/middleware/` |
| `src/console/` | `src/bootstrap/console/` |
| `modules::contracts()` | `src/bootstrap/contracts/` |
| `database/seeders/mod.rs` | `src/bootstrap/seeders/` (appelle les seeders de `auth` et `blog`) |
| `src/testing.rs` | `src/bootstrap/testing/` (toujours `app::testing`, exigé par `#[laravel::test]`) |
| `database/migrations/…create_users_table` | `src/modules/auth/database/migrations/` |
| `database/migrations/…create_cache_table`, `…create_jobs_table` | `src/modules/core/database/migrations/` |
| `database/schema/` (vide) | supprimé, avec `.with_schema(…)` |
| `src/events/`, `src/listeners/` (exemples générés) | supprimés |
| `tests/*.rs` (12 fichiers) | `tests/<module>/main.rs` + un fichier par sujet : `core/`, `auth/`, `users/`, `blog/`, `bootstrap/` (architecture, contrats, routes globales) |

Nouvelle règle dans `tests/bootstrap/architecture.rs` : aucun module n'importe `bootstrap`.

**1. Vérifier que ta base reconnaît les migrations déplacées**, depuis `apps\backend` (Docker doit tourner) :
```powershell
cd apps\backend
laravel migrate:status
```
Attendu : toutes les migrations sont en `ran`, et **aucune** n'est en `ran, not registered` ni en attente. `laravel migrate` ne doit rien jouer.

**2. Vérifier :**
```powershell
cargo test
npm run check
laravel route:list
laravel dev
```
Attendu :
- `cargo test` : 57 tests OK, regroupés en 5 exécutables (`auth`, `blog`, `bootstrap`, `core`, `users`) ; un seul module se lance avec `cargo test --test blog` ;
- `route:list` : 49 routes, sans `/broadcasting/auth` ;
- l'application se comporte comme avant (connexion, admin, blog).

Arrête ensuite le serveur avec `Ctrl+C`.

- [x] Étape G2 OK (19/12/2026) : `migrate:status` → 6 migrations `ran`, aucune « not registered » ; 57 tests OK en 5 exécutables (auth 9, blog 13, bootstrap 5, core 8, users 18) + 4 tests unitaires ; `route:list` → 49 routes, sans `/broadcasting/auth`.

---

## Étape H : LIV-0 — préalables (workspace Bun, vérification de G et G2)

À partir d'ici, le guide suit le dossier `docs/` : chaque étape H à P est une livraison de `docs/08_PLAN_CONSTRUCTION_NITRO.md` (LIV-0 à LIV-8), et le registre `docs/07_REGISTRE_DECISIONS_NITRO.md` fait foi. Le front devient **Vue** et le mobile **React Native (Expo) + Uniwind** (D-013, D-014) ; NitroUI est abandonné.

**But** : partir d'une base vérifiée (G et G2 n'ont jamais été vérifiées) et passer à un workspace Bun (D-060).

Ce qui a changé (construit et contrôlé le 19/12/2026) :

| Avant | Après |
|---|---|
| `apps/backend/package-lock.json`, `apps/backend/node_modules` (npm) | `package.json` + `bun.lock` + `node_modules` **à la racine** (workspace : `apps/backend`, `packages/*`) |
| `overrides` (vite → vite-plus-core) dans `apps/backend/package.json` | déplacé dans le `package.json` racine (un workspace n'accepte les overrides qu'à la racine) |
| script `dev` : `npm run dev:server`… | `bun run dev:server`… |
| — | `packages/i18n` (`@app/i18n`, fr.json / en.json vides) et `packages/tokens` (`@app/tokens`, `theme.css` avec les jetons connus) (D-064) |
| — | `scripts/couverture.ts` : contrôle du dossier `docs/` (D-082) |
| `AGENTS.md` : commandes npm | commandes bun |

Contrôlé de mon côté : `bun install` (213 paquets), `bun run types:check`, `bun run check` (46 fichiers) et `bun run build` passent ; `vite` résout bien vers `@voidzero-dev/vite-plus-core` 8.3.8001 ; `bun scripts/couverture.ts` → 0 erreur.

Non modifié : `apps/backend/.github/workflows/ci.yml` utilise encore npm. GitHub ne lit que le `.github` à la racine d'un dépôt, donc ce fichier est inactif tant qu'il n'y a pas de dépôt ; il sera revu avec `git init`.

**1. Démarrer la base Nitro**, depuis la racine (les conteneurs `agrements-*` d'un autre projet peuvent tourner à côté, ils n'utilisent pas le port 5433) :
```powershell
docker compose up -d
docker compose ps
```
Attendu : le conteneur Postgres de ce projet est `healthy` sur `127.0.0.1:5433`.

**2. Vérifier l'étape G** (contrats), en suivant sa section plus haut, puis cocher « Étape G OK ».

**3. Vérifier l'étape G2** (bootstrap + modules), en suivant sa section plus haut. Remplace seulement `npm run check` par `bun run check`. Puis cocher « Étape G2 OK ».

**4. Vérifier le workspace Bun**, depuis la racine :
```powershell
bun install
cd apps\backend
bun run types:check
bun run check
bun run dev
```
Attendu :
- `bun install` ne réinstalle rien de nouveau ; il n'y a **pas** de `package-lock.json` ni de `node_modules` complet dans `apps\backend` ;
- `types:check` et `check` sans erreur ;
- `bun run dev` démarre le serveur, la queue et Vite ; l'application se comporte comme avant (connexion, admin, blog). Arrête ensuite avec `Ctrl+C`.

`laravel dev` reste possible ; si tu l'utilises, dis-moi s'il lance bien les trois processus.

**5. Contrôler le dossier `docs/`**, depuis la racine :
```powershell
bun run couverture
```
Attendu : `0 erreur(s)` et 29 avertissements, qui sont normaux : 27 « CA sans test » (aucun code de la v1 n'est encore écrit) et 2 décisions au statut Proposé (D-093, D-094), qui disparaîtront une fois tranchées.

**Rapprochement avec `Maquette.pen` (T0-02)** : fait le 19/12 après reconnexion de pen.dev. Les docs 00, 01, 03, 04, 05, 06, 07 et 09 sont alignés sur la maquette (décisions D-085 à D-092). La maquette a été corrigée et enregistrée. Les jetons sont reportés dans `packages/tokens/theme.css`. Deux propositions attendent votre réponse : D-093 et D-094 (docs/07).

- [x] Étape H OK (19/12/2026) : Postgres `healthy` sur 5433 ; `bun install` sans changement, pas de `package-lock.json` dans `apps/backend`, `vite` → vite-plus-core 8.3.8001 ; `types:check`, `check`, `build` OK ; `bun run dev` lance server, queue et Vite (5173) ; en admin : `/`, `/admin`, `/admin/users`, `/admin/roles`, `/admin/blog/posts`, `/admin/blog/categories`, `/blog` → 200 avec leur page de module ; sans session → `/login` ; API : login → `/api/me` (`is_super`) → logout 204 → 401, mauvais mot de passe 422 ; `bun run couverture` → 0 erreur, 29 avertissements ; T0-02 fait. Serveur arrêté ensuite.

---

## Étape I : LIV-1 — T1-06, routes en trois fichiers et vitrine `/`

**But** (D-095, D-097) : chaque module range ses routes dans trois fichiers, et l'application a trois zones : **site** (`/`, sans connexion), **app** (`/app`) et **admin** (`/admin`).

Ce qui a changé (construit et contrôlé le 24/12/2026) :

| Avant | Après |
|---|---|
| `src/modules/<m>/routes.rs` (fonctions `guest`, `app`, `admin`, `public_api`, `protected_api`) | `src/modules/<m>/routes/{site,app,api}.rs` + `mod.rs`, dans les 4 modules ; un fichier vide existe quand même (`users`, `blog`) |
| le provider appelait 2 à 4 fonctions de `core::routing` | une seule ligne : `routing::modules(app, routes::site, routes::app, routes::api)` |
| groupes `core::routing::{app, admin, guest, public_api}` et `auth::routing::protected_api` | groupes nommés **dans** les fichiers : `routing::invites` (site.rs), `routing::admin` (app.rs), `auth::routing::protege` (api.rs) |
| `/` = accueil connecté | `/` = **vitrine** publique (S00, page `core/site/home`) ; l'accueil connecté passe à **`/app`** |
| après connexion : `/` | `/admin` si l'utilisateur a `admin.access`, sinon `/app` (la page demandée avant la connexion reste prioritaire) |
| un connecté qui ouvre `/login` allait sur `/` | il va vers son espace : `/admin` ou `/app` |
| `/api/version` dans `bootstrap/routes/api.rs` | dans `core/routes/api.rs` ; `bootstrap/routes` ne garde que les deux 404 |
| — | contrat `Authorizer` : nouvelle méthode `authenticated` (implémentée par `auth`) ; fonction `core::routing::space` qui donne l'espace d'un utilisateur |
| — | test d'architecture : chaque module a exactement `routes/{mod,site,app,api}.rs`, et plus de `routes.rs` |

La vitrine est volontairement simple (nom, « Se connecter » ou « Accéder à mon espace »). Elle prendra l'apparence de la maquette avec le portage Vue (T1-01). Les liens « accueil » des deux coques pointent maintenant vers `/app`.

Contrôlé de mon côté : `cargo build` sans avertissement, `cargo fmt --check`, **62 tests** verts (les 57 d'avant, adaptés aux nouvelles adresses, + 5 nouveaux : vitrine invité, vitrine connecté, connexion admin → `/admin`, retour à la page demandée, trois fichiers de routes), `laravel contracts:export` (type `SiteHomeProps`), `bun run types:check`, `bun run check`, `bun run build`. Base arrêtée ensuite.

**1. Démarrer la base**, depuis la racine :
```powershell
docker compose up -d
```

**2. Tests et routes**, depuis `apps\backend` :
```powershell
cargo test
cargo backend route:list
```
Attendu : 62 tests verts ; dans la liste, `GET /` → `home::site`, `GET /app` → `home::app`, `GET /admin` → `home::admin`, `GET /api/version`, et les mêmes routes qu'avant pour le reste.

**3. Front**, depuis `apps\backend` :
```powershell
bun run types:check
bun run check
```

**4. Dans le navigateur**, avec `bun run dev` :
- sans session, `http://localhost:8000/` affiche la vitrine avec « Se connecter » ; `/app` et `/admin` renvoient vers `/login` ;
- connexion avec `admin@example.com` → arrivée sur `/admin` ; ouvrir `/` → bouton « Accéder à mon espace » qui mène à `/admin` ; ouvrir `/login` → renvoi vers `/admin` ;
- déconnexion, puis connexion avec `member@example.com` → arrivée sur `/app` ; `/` → « Accéder à mon espace » mène à `/app`.

Arrête ensuite avec `Ctrl+C`, puis dis-moi « vérifie T1-06 ».

- [x] Étape I · T1-06 OK (24/12/2026) : 62 tests verts, `cargo fmt --check`, `types:check`, `check` OK ; `route:list` : `/` → `home::site`, `/app`, `/admin`, `/api/version` ; serveur réel (port 8010) : invité `/` → vitrine (`space` null), `/app` et `/admin` → `/login` ; `admin@example.com` → `/admin`, vitrine `space=/admin`, `/login` → `/admin` ; `member@example.com` → `/app`, vitrine `space=/app`, `/login` → `/app`. Serveur et base arrêtés ensuite.

### T1-01 — Socle Vue : coque, barre latérale, thème

**But** (D-013, D-094, D-096, D-100, D-037) : les pages passent à Vue 3, dans la coque de la maquette.
- **Barre latérale** de 72 px : logo, Accueil, les modules, ⋯ puis « Se déconnecter ». Elle est calculée par le serveur.
- **Topbar** avec le menu de l'avatar.
- **Onglets** du module ouvert.
- **Thèmes** sombre et clair.

Ce qui a changé (construit et contrôlé le 24/12/2026) :

| Avant | Après |
|---|---|
| tout le front en React (`resources/js/app.tsx`) | entrée **Vue** `resources/js/app.ts` (pages `.vue`) + entrée React provisoire `resources/js/react-app.tsx` (renommée : TypeScript n'accepte pas `app.ts` et `app.tsx` côte à côte) ; `app.html` choisit l'entrée selon le module : **`core` en Vue**, les autres encore en React jusqu'à T1-04. Passer de l'un à l'autre recharge la page. |
| pages `core/*.tsx` | `core/ui/pages/{site/home,home,admin/home,error}.vue` ; coques `ShellLayout.vue` et `SiteLayout.vue`, composants `AppIcon`, `AppTooltip` (M04), `AppLogo`, `MoreModules` (M07), `UserMenu` (M01), `ImpersonationBanner` (M90) |
| menu écrit en dur dans `admin.tsx` | `navigation.rs` dans `users` et `blog` (onglets + droits exigés) ; `core::navigation` filtre (droits), trie (ordre de l'organisation, puis les plus récents), découpe (5 dans la barre, le reste sous ⋯) ; prop partagée **`navigation`** |
| — | thème : cookie `theme` (sombre par défaut), prop partagée **`theme`**, `data-theme` posé par `app.html` ; route `PUT /preferences/theme` (bascule dans le menu de l'avatar) |
| couleurs `zinc` de Tailwind | jetons de `@app/tokens/theme.css` (`resources/css/shell.css`), police Urbanist (`@fontsource/urbanist`), icônes Lucide (`lucide-vue-next`) |
| vitrine React simple | vitrine Vue de la maquette ; ses 4 atouts viennent du serveur (aucune liste en dur, D-105) |
| `types:check` = `tsc` | `vue-tsc --noEmit` (vérifie aussi les `.vue`) |

Volontairement absents de la topbar, faute de destination (D-042) :
- la recherche `Ctrl K` (M03) ;
- FR/EN : arrive en T1-03 ;
- la cloche (M02) ;
- « Mon profil » et « Mes permissions » : arrivent avec S60, en T3-05.

Pas encore de modules désactivables ni d'ordre réglé par l'organisation : ils dépendent du module `settings` (phase 6). Pour l'instant, tous les modules sont actifs et les plus récents passent en premier.

Contrôlé de mon côté :
- `cargo build` et `clippy` sans avertissement, `cargo fmt --check` ;
- **73 tests** verts : 62 d'avant + 5 tests unitaires de `core::navigation` (5 places, ⋯, ordre, droits) + 6 tests de la coque (barre admin, membre, droits par onglet, invité, thème du cookie, `PUT /preferences/theme`) ;
- `vue-tsc`, `bun run check` et `bun run build` ;
- dans Chrome, avec un serveur sur le port 8010 et le compte admin :
  - vitrine conforme à la maquette ;
  - `/admin` dans la coque, avec l'infobulle « Blog » au survol ;
  - menu de l'avatar et bascule clair/sombre, conservée après rechargement ;
  - aller-retour vers une page encore en React (`/blog`), sans erreur dans la console ;
  - ensuite : retour au thème sombre, déconnexion, serveurs et base arrêtés.

**1. Dépendances**, depuis la racine :
```powershell
bun install
```

**2. Tests et contrôles**, avec la base démarrée (`docker compose up -d`), depuis `apps\backend` :
```powershell
cargo test
bun run types:check
bun run check
```
Attendu : 73 tests verts, et aucune erreur pour `vue-tsc` ni pour `check`.

**3. Dans le navigateur**, avec `bun run dev` :
- `/` : la vitrine de la maquette (logo, « Espace interne », 4 atouts) ;
- connexion `admin@example.com` → `/admin` dans la coque :
  - à gauche : logo, Accueil allumé, Blog et Utilisateurs, chacun avec une infobulle au survol, et la déconnexion en bas ;
  - pas de ⋯, car il n'y a que 2 modules ;
- clic sur l'avatar : « Thème sombre » bascule en clair, et le choix reste après un rechargement ; remets le sombre ;
- clic sur Blog ou Utilisateurs : les pages encore en React s'ouvrent avec un rechargement, l'ancien style est normal jusqu'à T1-04 ; « Administration » ramène à `/admin` ;
- connexion `member@example.com` → `/app` : seulement Accueil et Blog dans la barre.

Arrête ensuite avec `Ctrl+C`, puis dis-moi « vérifie T1-01 ».

- [x] Étape I · T1-01 OK (24/12/2026) : 73 tests verts, `vue-tsc`, `check`, `cargo fmt --check` OK ; sur ton `bun run dev` (8000 + Vite 5173) : vitrine `core/site/home` en entrée Vue avec 4 atouts ; `admin@example.com` → `/admin`, barre Blog (5 onglets) + Utilisateurs (2), pas de ⋯ ; `member@example.com` → `/app`, barre Blog (Articles seul) ; `/blog` servie par l'entrée React ; `PUT /preferences/theme` light → `data-theme="light"` ; Vite compile les `.vue`, la coque et `shell.css`.

### T1-07 — Aucun élément statique : `bun run statiques`

**But** (D-105, NFR-11, CA-30) : aucune liste d'options, d'entrées de menu ou d'onglets n'est écrite dans un composant. Elles viennent du serveur (`navigation`, props des pages, référentiels), filtrées par droits.

Ce qui a changé (construit et contrôlé le 24/12/2026) :

| Fichier | Rôle |
|---|---|
| `scripts/statiques.ts` | parcourt `apps/backend/src/modules/*/ui`, `apps/backend/resources/js` et `apps/mobile` (quand il existera) ; refuse 5 formes de liste en dur : prop de liste liée à un tableau littéral (`:options="[…]"`, `tabs={[…]}`), `v-for` sur un tableau littéral, tableau de plusieurs objets-entrées (`label`, `href`, `route`, `icon`…), `.map(` sur des libellés littéraux ou variable `options = ['a', 'b']`, `<option value="x">` à valeur fixe (l'option vide « Tous » reste permise) |
| `scripts/statiques.test.ts` | 8 tests : chaque forme refusée, et le code qui lit le serveur accepté |
| `package.json` (racine) | `bun run statiques`, `bun run test:scripts` |
| `apps/backend/package.json` | `bun run check` = `vp check` **puis** `statiques` |
| `tests/core/shell.rs` | le test « un onglet exige tous les droits de sa page » porte `couvre: CA-30` (retirer un droit retire l'entrée, sans toucher au front) |

Exception justifiée : commentaire `statiques: autorisé — <raison>` sur la ligne ou au-dessus.

Pages React pas encore portées, signalées sans faire échouer, en attendant T1-04 :
- `core/ui/layouts/admin.tsx` : son menu écrit en dur ;
- `blog/ui/pages/posts/index.tsx` : son filtre « Brouillons / Publiés ».

Cette liste ne peut que diminuer. Le script échoue si un fichier listé n'a plus de liste en dur ou n'existe plus.

Contrôlé de mon côté :
- `bun run statiques` : 52 fichiers, 0 liste en dur ;
- `bun test scripts` : 8 tests verts ;
- `bun run check` passe ;
- un composant d'essai avec `<option value="actif">` et `v-for="m in ['Stock', 'RH']"` fait échouer le contrôle (2 listes signalées, code de sortie 1), puis il a été supprimé ;
- `bun run couverture` : 0 erreur, 30 avertissements (CA-30 a maintenant un test).

**À faire**, depuis la racine :
```powershell
bun run statiques
bun run test:scripts
cd apps\backend
bun run check
```
Attendu : 0 liste en dur (avec l'avertissement des 2 pages React en attente), 9 tests verts (le 9e, ajouté en T1-02, vérifie que les fichiers de test ne sont pas parcourus), `check` sans erreur.

**Essai de l'échec** (facultatif) : ajoute `<option value="actif">Actif</option>` dans le `<template>` de `src\modules\core\ui\pages\home.vue`, relance `bun run check` : il doit échouer en citant la ligne. Retire-la ensuite.

Puis dis-moi « vérifie T1-07 ».

- [ ] Étape I · T1-07 OK

### T1-02 — Composants de base dans `packages/ui`, test des contrastes

**But** (PORT-02, NFR-03, D-018, D-070) : les atomes et molécules de la maquette en Vue, accessibles, pour construire chaque écran avec les mêmes pièces. Ils sont dans un paquet à part, `packages/ui` (`@app/ui`), et non dans `core` : c'est ta consigne du 24/12, inscrite comme **D-107**.

Ce qui a changé (construit et contrôlé le 24/12/2026) :

| Fichier | Rôle |
|---|---|
| `packages/ui/src/` | `BaseButton` (primaire, secondaire, fantôme, danger ; sm/md ; chargement ; lien avec `href`), `BaseIconButton` (libellé obligatoire = nom accessible + infobulle), `BaseTooltip` (300 ms, focus clavier, Échap), `BaseInput`, `BaseTextarea`, `BaseSelect` (options en prop), `BaseCheckbox` (3 états), `BaseRadioGroup`, `BaseSwitch`, `BaseField` (libellé, aide, erreur reliés au champ), `BaseBadge` (neutre, success, warning, danger, accent ; point ou icône), `BaseAvatar` (photo ou initiales), `BaseIcon` (icônes Lucide nommées par le serveur), `SettingRow`, `SkeletonRow`, `ViewSwitch`, `KpiCard` |
| `packages/ui/tests/components.test.ts` | 32 tests : états, attributs d'accessibilité, clavier, et « aucun texte en dur » sur chaque composant |
| `packages/tokens/contrast.test.ts` | 45 tests : 22 paires de jetons, telles que les composants les affichent, dans les deux thèmes, calculées depuis `theme.css` (fonds `soft` posés sur leur surface) |
| `apps/backend/src/modules/core/ui/` | la coque utilise `@app/ui` : infobulles de la barre latérale en `BaseTooltip` (Reka UI), avatar en `BaseAvatar`. `AppIcon`, `AppTooltip` et `icons.ts` sont partis dans le paquet |
| `resources/css/shell.css` | `@source` sur `packages/ui` pour Tailwind |
| `scripts/statiques.ts` | parcourt aussi `packages/ui/src` ; ignore les `*.test.ts` |
| `package.json` (racine) | `bun run test:tokens`, `bun run test:ui` |

Ce que le test des contrastes a trouvé :
- **Badge `danger` en clair : 4,49:1**, sous 4,5. **D-108**, validée le 24/12 : `danger` passe à `#D61919` (4,60:1) dans `theme.css` et dans la maquette.
- Le message de retour (vert) sur le fond de page clair tombait à 4,33:1. Il est maintenant posé sur une carte, comme le prévoit 04.
- 04 §2.1 arrondissait deux valeurs (4,88 et 4,65) : 4,86 et 4,66 en réalité. C'est corrigé.

Écarts volontaires avec la maquette, notés en 04 §4.1 : interrupteur éteint, bord des cases, texte du bouton danger, carte KPI accent en `accent-strong`. Tous servent à tenir les seuils.

Pas faits ici, et pourquoi :
- `PermissionRow` et `TeamCard` dépendent des portées et des équipes : ils arrivent avec leurs écrans.
- Chip de filtre, Pagination et Search Field ne sont pas dans la liste de 04 §4 : ils viendront avec les listes.

Contrôlé de mon côté :
- `bun run test:tokens` : 45 verts ;
- `packages/ui` : 32 tests verts, `check` et `types:check` OK ;
- `bun run test:scripts` : 9 verts ;
- `apps/backend` : `check` OK (statiques : 70 fichiers, 0 liste en dur), `types:check` OK, `build` OK ;
- les classes du paquet arrivent bien dans le CSS construit.

Pas encore vu dans un navigateur : les infobulles Reka de la barre latérale. C'est l'objet de l'essai ci-dessous.

**À faire**, depuis la racine (le paquet est nouveau, d'où `bun install`) :
```powershell
bun install
bun run test:tokens
bun run test:ui
bun run statiques
cd packages\ui
bun run check
bun run types:check
cd ..\..\apps\backend
bun run check
bun run types:check
```
Attendu : 45 et 32 tests verts, 0 liste en dur, aucune erreur de lint ou de types.

**Essai dans le navigateur** : base Docker démarrée, puis `bun run dev` dans `apps\backend`. Connecte-toi en `admin@example.com` et ouvre `/admin`.
- Survole une icône de la barre latérale : l'infobulle s'affiche à droite après un court délai.
- Navigue au clavier avec Tab : l'infobulle s'affiche dès que l'icône a le focus, et Échap la ferme.
- Les initiales de l'avatar s'affichent en haut à droite, et dans le menu.
- Passe en thème clair, puis remets le sombre.

Le logo (`AppLogo`) a aussi rejoint le paquet sous le nom `BaseLogo` : c'est l'atome « Atoms/Logo » de la maquette.

**Vérifié le 24/12/2026** : tous les contrôles sont verts. Sur ton serveur (port 8000), l'infobulle s'affiche au survol et au focus clavier, Échap la ferme, l'avatar et le thème clair fonctionnent, et la console est sans erreur.

- [x] Étape I · T1-02 OK

### T1-03 — Langues FR / EN : vue-i18n, clés du serveur

**But** (PORT-03, NFR-04, CA-23, D-036) : passer de FR à EN partout. Le serveur n'envoie plus aucune phrase, seulement des clés que le front traduit.

Ce qui a changé (construit et contrôlé le 24/12/2026) :

| Fichier | Rôle |
|---|---|
| `packages/i18n/src/fr.json`, `en.json` | 103 clés par module (`core`, `auth`, `users`, `blog`) ; règles communes sous `core.validation.*` |
| `packages/i18n/src/index.ts` | `parseMessage` et `translate` : une clé porte ses valeurs comme une URL, `users.user.created?name=Nina` |
| `src/modules/core/i18n.rs` | `message(clé, &[("name", &nom)])` côté Rust, qui encode les valeurs |
| validateurs, `invalid!`, refus des politiques, flashs | des clés (`core.validation.max_length?max=:max`, `blog.post.own_only`…) |
| `navigation.rs`, vitrine | libellés et atouts en clés |
| `core/controllers/preferences.rs` | cookie `locale` (français par défaut), `PUT /preferences/locale` (ouverte aux invités) |
| props partagées | `locale` et `locales` (les choix FR / EN viennent du serveur, D-105) ; `app.html` pose `<html lang>` |
| `resources/js/app.ts`, `core/ui/i18n.ts` | vue-i18n branché sur `@app/i18n` |
| `core/ui/composables/useLocale.ts` | `useLocale()` (langue et bascule) et `useTranslate()` (`t` pour les textes de la page, `tr` pour les messages du serveur) |
| `packages/ui/src/LanguageSwitch.vue` | la bascule FR / EN de la maquette, dans la barre du haut et la zone site |
| `core/ui/` (coque, menus, vitrine, accueils, erreur) | plus aucun texte en dur |
| `core/ui/hooks/use-translate.ts` | provisoire : les pages React traduisent les messages du serveur jusqu'à T1-05 |
| `scripts/i18n.ts` | contrôle : mêmes clés dans fr et en, aucune clé du code absente, pas de syntaxe réservée de vue-i18n ; branché dans `bun run check` |
| `tests/core/locale.rs` | langue par défaut, cookie, bascule par un invité, clés à la place des phrases |

**Limite connue** : les pages React (connexion, utilisateurs, rôles, blog) traduisent déjà les messages du serveur, mais leurs propres libellés restent en français jusqu'à leur portage en T1-04. CA-23 (« aucun texte français ne reste à l'écran ») ne sera donc tenu qu'après T1-04. PORT-03 reste « En cours » d'ici là. *(Levée le 24/12/2026 par T1-04, voir plus bas.)*

Contrôlé de mon côté :
- `cargo test` : 78 tests verts (73 + 2 tests unitaires des clés + 3 tests de langue) ; `clippy` et `fmt` propres ;
- `bun run test:scripts` : 15 verts ; `test:ui` : 34 ; `test:tokens` : 45 ;
- `bun run check` (avec statiques et i18n : 103 clés, 0 erreur), `types:check`, `build` : OK ;
- une page d'essai avec une clé inexistante fait échouer `bun run i18n`, puis elle a été supprimée ;
- dans Chrome sur ton serveur : la vitrine passe entièrement en anglais, l'erreur de connexion arrive en anglais (« These credentials do not match any account. »), la coque admin aussi (titre, barre latérale, `<html lang="en">`), puis retour au français, sans erreur dans la console. J'ai remis le français et le thème sombre, puis je me suis déconnecté.

**À faire**, depuis la racine (`vue-i18n` est une nouvelle dépendance) :
```powershell
bun install
bun run test:scripts
bun run i18n
cd apps\backend
cargo test
bun run check
bun run types:check
```
Attendu : 15 tests verts, 103 clés sans erreur, 78 tests Rust verts, `check` et `types:check` sans erreur.

**Essai dans le navigateur** (`bun run dev`). Au premier chargement après `bun install`, Vite pré-optimise `vue-i18n` : si la page reste blanche, recharge-la une fois.
- Sur `/`, clique sur **EN** en haut à droite : toute la vitrine passe en anglais.
- Sur `/login`, tente un mauvais mot de passe : le message d'erreur est en anglais (les libellés React restent en français jusqu'à T1-04).
- Connecte-toi : la coque admin est en anglais. Repasse en **FR**.

Puis dis-moi « vérifie T1-03 ».

- [ ] Étape I · T1-03 OK

### T1-04 et T1-05 — Toutes les pages en Vue, React retiré

**But** (PORT-04, PORT-05, SEC-15, NFR-09, et la fin de CA-23) : connexion, utilisateurs, rôles et blog passent en Vue avec les composants de `@app/ui`. Les pages fonctionnent comme avant, sans aucun texte en dur, puis React disparaît du web.

Ce qui a changé (construit et contrôlé le 24/12/2026) :

| Fichier | Rôle |
|---|---|
| `core/ui/components/ConfirmButton.vue`, `Pagination.vue` | action en deux temps (Supprimer → Confirmer), pied de liste paginée |
| `auth/ui/pages/login.vue` | connexion dans la zone site (bascule FR / EN comprise) |
| `users/ui/pages/{users,roles}/*.vue`, `components/UserForm.vue`, `RoleForm.vue` | comptes et rôles dans la coque `ShellLayout` : recherche, badges, impersonation, droits groupés par domaine |
| `blog/ui/pages/**/*.vue`, `components/PostForm.vue`, `AuthorForm.vue`, `RichEditor.vue` | blog, rédaction, catégories, tags, auteurs ; éditeur TipTap en `@tiptap/vue-3`, avec une barre d'icônes dotées d'infobulles |
| `blog/ui/components/choices.ts` | listes déroulantes « aucun / un identifiant » (auteur, catégorie, compte relié) |
| `blog/ui/format.ts` | dates dans la langue de l'interface (« 7 déc. 2026 » / « Dec 7, 2026 ») |
| `blog/contracts.rs`, `controllers/posts.rs` | le filtre de statut des articles (Tous, Brouillons, Publiés) vient du serveur : `status` et `status_options` (D-105) |
| `packages/ui` | `ariaLabel` sur `BaseInput` et `BaseSelect` (recherche et filtre sans libellé visible), icône `plus` |
| `packages/i18n` | 216 clés (113 de plus) : chaque libellé des pages portées |
| supprimés | les 31 fichiers `.tsx` du web, `core/ui/hooks/`, `resources/js/react-app.tsx` ; paquets `react`, `react-dom`, `@inertiajs/react`, `@tiptap/react`, `@vitejs/plugin-react`, `@types/react*` |
| `app.html`, `app.ts`, `vite.config.ts`, `tsconfig.json` | une seule entrée Vue, plus de rechargement entre React et Vue ; Vite surveille `packages/contracts` (voir ci-dessous) |
| `bootstrap/testing` `assert_module_page` | exige le fichier `.vue` |
| `scripts/statiques.ts` | plus de liste d'attente du portage ; le `.tsx` reste contrôlé pour le mobile |

Contrôlé de mon côté :
- `cargo test` : 78 tests verts (le test de la liste des articles vérifie aussi `status_options`) ; `clippy` et `fmt` propres ;
- `bun run test:ui` : 35 verts (+1 pour `ariaLabel`) ; `test:tokens` : 45 ; `test:scripts` : 15 ;
- `bun run check` : statiques (65 fichiers, 0 liste en dur) et i18n (216 clés, 0 erreur, aucune clé inutilisée) ; `types:check` et `build` : OK ;
- dans Chrome sur ton serveur : les 19 pages s'affichent (connexion comprise). Testés à la main : la liste des utilisateurs, le filtre « Brouillons », le gras dans l'éditeur (le bouton s'allume), une connexion refusée (message traduit, mot de passe vidé). En anglais : formulaire de rôle vide (« This field is required. »), dates du blog. J'ai remis le français et le thème sombre, puis je me suis déconnecté.

**Piège rencontré** : après `laravel contracts:export`, le plugin Vue de Vite gardait l'ancien contrat (la page des articles restait noire, `status_options` inconnu), car `packages/contracts` est hors du dossier qu'il surveille. `vite.config.ts` ajoute maintenant ce dossier à la surveillance. Si une page reste noire après un changement de contrat, relance `bun run dev`.

**À faire**, depuis la racine (dépendances retirées et `@tiptap/vue-3` ajouté) :
```powershell
bun install
bun run test:ui
cd apps\backend
cargo test
bun run check
bun run types:check
bun run build
```
Attendu : 35 tests verts, 78 tests Rust verts, `check` (0 liste en dur, 216 clés), `types:check` et `build` sans erreur.

**Essai dans le navigateur** : relance `bun run dev` (React est retiré), puis :
- `/login` : la carte de connexion en Vue ; un mauvais mot de passe affiche l'erreur sous l'e-mail ;
- connecté en admin : Utilisateurs (recherche, « Agir en tant que » → « Devenir … »), Rôles (droits groupés), Blog › Rédaction (filtre de statut, édition, barre de l'éditeur avec infobulles, couverture), Catégories, Étiquettes, Auteurs, puis Blog › Articles et un article ;
- passe en **EN** : aucun texte français ne doit rester (CA-23), puis repasse en **FR**.

Puis dis-moi « vérifie T1-04 ».

- [x] Étape I · T1-04 et T1-05 OK (24/12/2026 : 78 tests Rust, 95 tests JS, `check` et types OK ; 20 pages en anglais sans texte d'interface français, seules les données saisies restent en français ; aucune erreur console)

### T1-08 — Écrans portés fidèles à la maquette

**But** : les écrans portés en T1-04 suivent maintenant `Maquette.pen` (S01, S20, S40, M20, M43). Chaque composant a été construit au moment où un écran en avait besoin. Aucune fonction serveur n'a été ajoutée : ce que la maquette montre sans back-end (SSO, mot de passe oublié, invitations, équipes, statuts, KPI, recherche globale, cloche) reste caché (D-042).

Ce qui a changé (construit et contrôlé le 25/12/2026) :

| Fichier | Rôle |
|---|---|
| `packages/ui/src/fields.ts` | champs de la maquette : fond `surface-raised`, bord `border`, focus `inverse`, erreur `danger` en 1,5 px |
| `packages/ui` : `SearchField`, `Breadcrumb`, `PageHeader`, `TabsBar`, `UserCell`, `RoleTag`, `ActionMenu` + `ActionMenuItem`, `PaginationBar`, `EmptyState`, `TableCard` + `tableClasses`, `ConfirmDialog`, `BaseToast` | molécules et organismes de la maquette, sans texte en dur ; 26 tests de plus (`tests/screens.test.ts`) |
| `packages/ui` : `FileDropzone` (ajouté à la vérification) | dépôt de fichier de la maquette : zone pointillée « Glisser l'image ici ou parcourir » (glisser-déposer ou clic), puis aperçu, nom, détails, « Remplacer » et « Retirer » ; posé sur la couverture des articles |
| `core/contracts.rs` `PageOf` | `from`, `to` et `links` : le serveur envoie le rang (« 1–7 sur 48 ») et les pages numérotées, avec les ellipses ; test unitaire de l'algorithme |
| `core/ui/layouts/ShellLayout.vue` | `PageHeader` (titre, sous-titre, actions), `TabsBar`, fil d'Ariane sur les sous-pages (`crumbs`), message de retour en toast (fermé au bout de 6 s) |
| `core/ui/components/ConfirmAction.vue` + `confirm.ts` | la page pose une demande, la boîte M43 s'ouvre, « Confirmer » envoie la requête ; remplace `ConfirmButton.vue` (supprimé) |
| `core/ui/components/Pagination.vue` | rang et boutons ronds numérotés |
| `auth/ui/pages/login.vue` | S01 : colonne de connexion (logo, carte, « Retour au site », langue) et panneau rouge « Bon retour ! » avec l'aperçu de l'app (`public/images/login-preview-{dark,light}.webp`, selon le thème ; grands écrans seulement) |
| listes utilisateurs, rôles, articles, auteurs, catégories, étiquettes | carte de liste avec la recherche dedans (lancée seule après 300 ms), menu ⋯ (Modifier, Agir en tant que, Publier, Supprimer), confirmation M43 (le rôle se supprime en recopiant son nom), état vide avec « Réinitialiser » |
| formulaires | dans une carte `surface` ; fil « Module › Onglet › Fiche » |
| `users/contracts.rs` | la prop de la fiche s'appelle `account` : `user` écrasait l'utilisateur connecté, et la barre du haut affichait la personne modifiée (bug d'avant T1-08) ; test ajouté |
| `packages/i18n` | 252 clés (+40 nouvelles, 6 retirées car plus employées) |
| `packages/tokens/contrast.test.ts` | 6 paires de plus (bords et textes posés sur `surface-raised`, icône du toast, « parcourir » sur `surface`) |
| `docs/04` §4 | correspondance maquette ↔ code, écarts (pagination, chevron du fil), composants pas encore construits |

Contrôlé de mon côté :
- `cargo test` : 79 tests verts ; `clippy` et `fmt` propres ;
- `bun run test:ui` : 61 verts ; `test:tokens` : 55 ; `test:scripts` : 15 ;
- `bun run check` : 81 fichiers, 0 liste en dur ; 252 clés, 0 erreur ; `types:check` et `build` : OK ;
- Chrome sur ton serveur :
  - connexion S01 ;
  - liste des utilisateurs, menu ⋯ et boîte « Supprimer Éditeur ? », annulée : rien n'a été supprimé ;
  - Rédaction ;
  - fiche « Membre » en **clair** et en **EN**, puis enregistrement sans changement : toast « User "Membre" updated. » ;
  - état vide (« zzz ») ;
  - 15 autres pages sans erreur console.
  
  J'ai remis le sombre et le français, puis je me suis déconnecté.

**À faire**, depuis la racine :
```powershell
bun run test:ui
bun run test:tokens
cd apps\backend
cargo test
bun run check
bun run types:check
```
Attendu : 61 tests UI, 55 contrastes, 79 tests Rust, `check` (0 liste en dur, 252 clés) et `types:check` sans erreur.

**Essai dans le navigateur** : relance `bun run dev`, car le contrat a changé (`PageOf`, `account`). Ensuite :
- `/login` : deux colonnes. Le panneau rouge n'apparaît que sur un écran large. En thème clair, l'aperçu passe en clair ;
- Utilisateurs : recherche dans la carte, menu ⋯ sur une ligne, « Supprimer » ouvre la boîte (Annuler ou Échap la ferment) ;
- Rôles : supprimer un rôle sans utilisateur demande de recopier son nom ;
- Blog › Rédaction : filtre de statut (il s'applique seul), menu ⋯, « Publier » ;
- une fiche : fil « Utilisateurs › Nom », ton nom reste en haut à droite ; après « Enregistrer », un toast apparaît en haut à droite ;
- passe en **EN** puis en **clair**, et reviens.

Puis dis-moi « vérifie T1-08 ».

- [x] Étape I · T1-08 OK (25/12/2026 : composant de dépôt de fichier oublié, ajouté pendant la vérification et posé sur la couverture des articles ; 79 tests Rust, 61 tests UI, 55 contrastes, `check`, types et build OK ; dans Chrome, couverture vide puis remplie, aucune erreur console)

---

## Étape U — Module utilisateurs complet (D-109)

Le module utilisateurs est construit en entier avant le reste, en quatre lots. Chaque lot se termine par « vérifie Ux » : U1 données et liste S20, U2 fiche S21 et suspension, U3 invitations et import, U4 équipes.

### U1 — Données des comptes et liste S20

**But** : les tables des comptes et des rôles suivent `docs/05` §2, et la liste S20 suit la maquette. Elle montre les indicateurs, les filtres par rôle et par statut, un badge de statut et la dernière connexion.

Ce qui a changé (construit et contrôlé le 25/12/2026) :

| Fichier | Rôle |
|---|---|
| migrations `users`, `roles`, `api_tokens` (modifiées, D-080) | `users` : `status` (invité, actif, suspendu, désactivé ; actif par défaut), `locale`, `timezone`, `theme`, `phone` (unique s'il est rempli), `last_login_at`, e-mail unique **sans tenir compte de la casse**. `roles` : `description`, `is_system` (un super-administrateur est forcément un rôle système), dates. `role_user` : `assigned_by`, `created_at`. `role_capability` : `scope` (own, team, all). `api_tokens` : `device` |
| `auth/models/user.rs` | `UserStatus` et ses libellés ; champs ajoutés au modèle et à la fabrique |
| `auth/access.rs` (nouveau) | refus de connexion selon le statut : « pas encore activé », « suspendu » ou « désactivé ». La date de connexion est enregistrée sur le web comme sur l'API. L'e-mail est comparé en minuscules |
| `users/queries/` | filtre par rôle et par statut ; `user_stats` compte les comptes, les rôles, les comptes actifs (et ceux créés ce mois-ci) et les comptes suspendus |
| `users/controllers/users.rs` + `contracts.rs` | la liste reçoit les filtres, les options des deux listes déroulantes (venues du serveur, D-105) et les chiffres. Un statut inconnu dans l'URL revient à « Tous » |
| `users/database/seeders` (nouveau) | comptes de la maquette en `@mzgroupe.ci`, avec leurs rôles, statuts et dernières connexions (Awa Mensah, Kofi Diallo, Fatou Ndiaye invitée, Yao Kouassi suspendu, Jean Koffi désactivé…) |
| `users/ui/pages/users/index.vue` | sous-titre « N comptes · N rôles », cartes « Comptes actifs » (+N ce mois-ci) et « Comptes suspendus » (chacune mène à la liste filtrée), filtres rôle et statut, colonnes Statut et Dernière connexion |
| `core/ui/composables/useLastSeen.ts`, `users/ui/status.ts` | « À l'instant », « Il y a 7 min », « Hier, 21:59 », une date au-delà ; couleur du badge selon le statut |
| `packages/ui/src/BaseSelect.vue` | correction : après un changement de langue, la liste déroulante gardait l'ancien libellé. Elle prend maintenant le libellé dans ses options. Test ajouté |
| `packages/i18n` | 277 clés (+27) |
| `docs/07` D-109, `docs/06` (ordre U1 à U4), `docs/08` (T1-08 rangée dans LIV-1) | registre et plan à jour |

Pas encore dans U1, et prévu plus tard :
- onglets avec compteurs, colonne et filtre Équipe : U4 ;
- carte et onglet Invitations, import, sélection multiple : U3 ;
- « Supprimer » est remplacé par « Désactiver » (D-052) : U2 ;
- carte « double authentification » : plus tard, avec la double authentification.

Contrôlé de mon côté :
- `cargo test` : 83 tests verts ; `clippy` et `fmt` propres ;
- `bun run test:ui` : 62 verts ; `test:tokens` : 55 ; `test:scripts` : 15 ;
- `bun run check` : 83 fichiers, 0 liste en dur ; 277 clés, 0 erreur ; `types:check` et `build` : OK ; `bun scripts/couverture.ts` : 0 erreur ;
- Chrome, sur **mon** serveur (port 8010) et **ma** base de test, supprimée ensuite ; ta base n'a pas été touchée :
  - connexion de Yao Kouassi refusée : « Ce compte est suspendu. Contactez votre administrateur. » ;
  - liste : 12 comptes, 13 rôles, 9 actifs dont 9 ce mois-ci, 1 suspendu ; badges et dernières connexions justes ;
  - filtre « Invité » : seule Fatou Ndiaye reste ;
  - état vide ;
  - **EN** et thème **clair** ;
  - aucune erreur console.

**Attention : la base est recréée.** Les migrations ont été modifiées (D-080). `migrate:fresh` **efface toutes les données de ta base `laravel`** (comptes, articles, images enregistrées), puis remet les comptes de démonstration : les anciens (`admin@example.com`, mot de passe `password`, etc.) et ceux de la maquette.

**À faire** :
1. Arrête `bun run dev` s'il tourne (Ctrl+C).
2. Dans `apps\backend` :
   ```powershell
   cargo run -- migrate:fresh --seed
   ```
   Attendu : 6 migrations, puis les seeders, sans erreur.
3. Toujours dans `apps\backend`, lance les contrôles :
   ```powershell
   cargo test
   bun run check
   bun run types:check
   ```
   Attendu : 83 tests Rust ; 0 liste en dur, 277 clés ; types sans erreur.
4. À la racine :
   ```powershell
   bun run test:ui
   bun run test:tokens
   ```
   Attendu : 62 tests UI et 55 contrastes.
5. Relance `bun run dev`.

**Essai dans le navigateur** :
- connecte-toi avec `yao.kouassi@mzgroupe.ci` / `password` : refus « Ce compte est suspendu… » sous l'e-mail. Même chose avec `jean.koffi@mzgroupe.ci` (désactivé) et `fatou.ndiaye@mzgroupe.ci` (pas encore activé) ;
- connecte-toi avec `admin@example.com` / `password`, puis ouvre Utilisateurs :
  - en haut : « 12 comptes · 13 rôles » et les deux cartes ;
  - clique sur la flèche de « Comptes suspendus » : seul Yao Kouassi reste ;
  - essaie le filtre de rôle (« Comptable ») puis le filtre de statut ; « Réinitialiser » sur l'état vide ;
- passe en **EN** : les filtres changent de langue sans recharger. Passe ensuite en **clair**, puis reviens.

Puis dis-moi « vérifie U1 ».

- [x] Étape U1 OK (25/12/2026 : base recréée par `migrate:fresh --seed` (6 migrations, 12 comptes, 13 rôles, colonnes et index de 05 §2) ; 83 tests Rust, 62 tests UI, 55 contrastes, `check` et types OK ; dans Chrome sur ton serveur, refus des comptes désactivé, invité et suspendu (e-mail en majuscules accepté), carte « Comptes suspendus », filtre « Comptable », EN et clair, aucune erreur console)

### U2 — Fiche utilisateur S21, suspension et réactivation

**But** : chaque compte a sa fiche, comme dans la maquette. Elle a quatre onglets (Profil modifiable en ligne, Rôles et permissions, Sessions, Activité) et deux actions : Suspendre (M21) et Réactiver (bandeau E21). Plus aucun compte n'est supprimé (D-052).

Décisions prises avec toi le 25/12 : prénom et nom séparés (**D-110**), grille des permissions de la maquette (**D-111**).

Ce qui a changé (construit et contrôlé le 25/12/2026) :

| Fichier | Rôle |
|---|---|
| migration `users` (modifiée, D-080) | `first_name` et `last_name` ; `name` reste le nom complet, recalculé |
| module `settings` (nouveau) | listes de référence minimales : postes, sites, motifs de suspension, motifs de départ (`reference_lists`, `reference_values`) |
| module `audit` (nouveau) + `core/audit.rs` | table `audit_logs` et contrat `AuditLog`. Sont journalisés : connexions réussies ou refusées, modification du profil, suspension, réactivation, levée automatique, désactivation, rôles ajoutés ou retirés, sessions fermées |
| migration `users` du module users (nouvelle) | `user_profiles` (poste, site, responsable), `suspensions`, `deactivations` |
| `users/actions/` | `update_profile`, `suspend_user`, `reactivate_user`, `deactivate_user` (sans bouton avant U3), `assign_role`, `unassign_role`, `sign_out_user`, `lift_expired_suspensions` (toutes les heures). Garde-fous : on n'agit pas sur son propre compte (RG-09) et le dernier super-administrateur actif le reste (RG-08) |
| `core/authz` (`CapabilitySpec`) | chaque droit déclare sa ressource, sa colonne et son groupe : c'est ce que montre la grille |
| `users/ui/pages/users/` | `show.vue` (Profil + barre d'enregistrement), `roles.vue` (rôles, M24, M25, grille), `sessions.vue` (appareils, M26, historique), `activity.vue` ; `edit.vue` **supprimé** |
| `users/ui/components/` | `UserFileLayout.vue` (en-tête, bandeau, onglets, carte Sécurité et Sessions), `SuspendDialog.vue` (M21) |
| `packages/ui` | nouveaux `FormDialog` (fenêtre à formulaire) et `SaveBar` (barre d'enregistrement), avec leurs tests ; listes, menus et infobulles passent au-dessus des fenêtres |
| liste S20 | le nom mène à la fiche ; menu ⋯ : « Ouvrir la fiche » remplace « Modifier » et « Supprimer » |
| création S22 | champs Prénom et Nom |
| `packages/i18n` | 455 clés (+178, 11 obsolètes retirées) |
| `docs/07` D-110, D-111, `docs/05`, `docs/06` | registre et plan à jour |

Pas encore dans U2, et prévu plus tard (ces boutons sont **cachés**, pas factices, D-042) :
- « Réinitialiser le mot de passe », « Prévenir par email », bouton « Désactiver » (M29) : U3, avec la file d'attente et les e-mails ;
- onglet Équipes et carte Équipes : U4 ;
- double authentification, « Mot de passe changé il y a », champs personnalisés : plus tard ;
- « Ouvrir le journal d'audit » : avec l'écran du journal (S50).

**À confirmer par toi** : je n'ai trouvé dans la maquette que « Absence longue durée » et « Départ volontaire ». J'ai donc ajouté des motifs provisoires aux données de démonstration :
- suspension : Congé sans solde, Enquête interne, Mesure disciplinaire, Compte compromis ;
- départ : Fin de contrat, Licenciement, Retraite.

Dis-moi s'il faut les changer.

Contrôlé de mon côté :
- `cargo test` : 95 tests verts (dont 14 pour la fiche) ; `clippy` et `fmt` propres ;
- `bun run test:ui` : 64 verts ; `test:tokens` : 55 ; `test:scripts` : 15 ;
- `bun run check` : 0 liste en dur ; 455 clés, 0 erreur ; `types:check` et `build` : OK ; `bun scripts/couverture.ts` : 0 erreur ;
- Chrome, sur **mon** serveur (port 8010) et **ma** base de test, supprimée ensuite ; ta base n'a pas été touchée :
  - fiche de Kofi Diallo : modification du nom, la barre apparaît, le toast confirme ;
  - suspension (motif, réactivation dans 30 jours) : badge « Suspendu », bandeau avec motif et date ; puis « Réactiver » ;
  - ajout du rôle « Lecteur » ; grille des permissions ; activité qui liste tout cela ;
  - sessions avec « Actuelle » et historique ; **EN** sans recharger ;
  - aucune erreur console avec les fichiers à jour.
- Trois défauts trouvés et corrigés pendant l'essai : listes déroulantes cachées sous les fenêtres, fenêtre de suspension qui se rouvrait après une réactivation, groupe « Administration » en double dans la grille.

**Attention 1 : la base est recréée.** Les migrations ont changé (D-080). `migrate:fresh` **efface toutes les données de ta base `laravel`**, puis remet les comptes de démonstration.

**Attention 2 : relance `bun run dev`.** Ton Vite actuel a gardé en mémoire l'ancienne version des contrats : sans redémarrage, la fiche reste noire (les props des nouvelles pages lui sont inconnues). Un arrêt et une relance suffisent.

**À faire** :
1. Arrête `bun run dev` (Ctrl+C).
2. Dans `apps\backend` :
   ```powershell
   cargo run -- migrate:fresh --seed
   ```
   Attendu : 9 migrations, puis les seeders, sans erreur.
3. Toujours dans `apps\backend` :
   ```powershell
   cargo test
   bun run check
   bun run types:check
   ```
   Attendu : 95 tests Rust ; 0 liste en dur, 455 clés ; types sans erreur.
4. À la racine :
   ```powershell
   bun run test:ui
   bun run test:tokens
   ```
   Attendu : 64 tests UI et 55 contrastes (65 depuis le correctif de la vérification).
5. Relance `bun run dev`.

**Essai dans le navigateur** (connecté avec `admin@example.com` / `password`) :
- Utilisateurs → clique sur **Kofi Diallo** : la fiche s'ouvre sur Profil ;
- change son téléphone ou son poste : la barre « Modifications non enregistrées » apparaît en bas. « Annuler » remet les valeurs, « Enregistrer » affiche un toast ;
- essaie le téléphone `0708` : message « format international » ;
- **Suspendre** : choisis un motif et « Automatique dans 30 jours » → badge « Suspendu » et bandeau rouge. Puis **Réactiver** ;
- ouvre la fiche de **Yao Kouassi** (suspendu) et de **Jean Koffi** (désactivé) : leurs bandeaux ;
- onglet **Rôles et permissions** : ajoute puis retire un rôle ; regarde la grille. Sur ta propre fiche, essaie de retirer « Super administrateur » : refus ;
- onglet **Sessions** : ta session « Actuelle » et l'historique ;
- onglet **Activité** : les actions que tu viens de faire, avec le filtre ;
- passe en **EN**, puis en **clair**, puis reviens.

Puis dis-moi « vérifie U2 ».

**Vérifié le 25/12/2026** sur ton serveur (8000), après la relance de `bun run dev` :
- base : 9 migrations, 12 comptes, Yao suspendu et Jean désactivé par les seeders ;
- contrôles : 95 tests Rust, 0 liste en dur, 455 clés, types, build, 65 tests UI, 55 contrastes ;
- navigateur : profil en ligne (refus de `0708`, Annuler, Enregistrer), suspension 30 jours puis réactivation, bandeaux de Yao et Jean, ajout et retrait du rôle Lecteur, refus sur ton propre rôle, sessions, activité et filtre, EN et thème clair. Aucune erreur console ;
- **un défaut trouvé et corrigé** : le bouton × « Retirer le rôle » ne réagissait pas. `BaseIconButton` (`packages/ui`) perdait le `@click` dans son infobulle ; il le transmet maintenant au bouton, avec un test. Le même correctif répare le bouton de suppression des catégories du blog ;
- les données de Kofi sont revenues à leur état initial (téléphone, rôles, statut actif). Le journal garde la trace de l'essai.

- [x] Étape U2 OK

### U3a — Invitations, création directe, mots de passe et e-mails

**Ce qui change** (maquette L7 validée le 25/12 avec les trois e-mails) :
- **S25 « Inviter »** (bouton de la liste Utilisateurs) : plusieurs e-mails en étiquettes, un téléphone par personne, des rôles. Deux modes : *envoyer une invitation* (lien valable 7 jours) ou *créer le compte tout de suite* (mot de passe temporaire, D-113) ;
- **E24** : les mots de passe temporaires s'affichent **une seule fois**, avec « Copier » (D-114) ;
- **S27 « Invitations »** : nouvel onglet du module Utilisateurs (renvoyer, révoquer, filtre par statut) ;
- **S05** : l'invité ouvre son lien, confirme son nom et choisit son mot de passe. Il arrive connecté. **E23** s'affiche si le lien est expiré, révoqué, déjà utilisé ou inconnu ;
- **M23 « Réinitialiser le mot de passe »** dans la fiche : envoyer un lien (S04, valable **60 minutes**) ou générer un mot de passe temporaire, en option déconnecter partout ;
- **S07** : un compte qui a un mot de passe temporaire doit le remplacer avant toute autre page ;
- **Suspendre** : nouvelle case « Prévenir par e-mail » ;
- **Mailpit propre au projet** (D-115) : les e-mails arrivent dans une boîte de test sur http://localhost:8026, jamais chez un vrai destinataire.

**Attention 1 : la base est recréée.** Les migrations ont changé (D-080). `migrate:fresh` **efface toutes les données de ta base `laravel`**, puis remet les comptes de démonstration. Moussa Koné (invitation expirée) et Fatou (invitation en attente) en font maintenant partie.

**Attention 2 : `.env` change à la main.** Le fichier `.env` n'est pas modifié pour toi.

**Attention 3 : relance `bun run dev`.** Les contrats ont changé. Le processus `queue` de `bun run dev` envoie les e-mails : sans lui, rien n'arrive dans Mailpit.

**À faire** :
1. Arrête `bun run dev` (Ctrl+C).
2. À la racine, démarre Mailpit (le conteneur Postgres reste tel quel) :
   ```powershell
   docker compose up -d
   ```
   Attendu : un conteneur `mailpit` démarré. http://localhost:8026 affiche une boîte vide.
3. Dans `apps\backend\.env`, remplace la ligne `MAIL_MAILER=log` par ces deux lignes :
   ```
   MAIL_MAILER=mailpit
   MAILPIT_URL=http://127.0.0.1:8026
   ```
   Facultatif, pour l'expéditeur de la maquette : `MAIL_FROM_ADDRESS=no-reply@mzgroupe.ci`.
4. Dans `apps\backend` :
   ```powershell
   cargo run -- migrate:fresh --seed
   ```
   Attendu : 9 migrations, puis les seeders, sans erreur.
5. Toujours dans `apps\backend` :
   ```powershell
   cargo test
   bun run check
   bun run types:check
   ```
   Attendu : 106 tests Rust ; 0 liste en dur, 619 clés ; types sans erreur.
6. À la racine :
   ```powershell
   bun run test:ui
   bun run test:tokens
   ```
   Attendu : 70 tests UI et 55 contrastes.
7. Relance `bun run dev`.

**Essai dans le navigateur** (connecté avec `admin@example.com` / `password`) :
- Utilisateurs → **Inviter** : saisis deux adresses (Entrée après chacune), un rôle, mode *invitation* → toast « Invitations envoyées : 2 ». Les deux e-mails sont dans http://localhost:8026 ;
- onglet **Invitations** : tes deux invitations, Fatou (en attente) et Moussa (expirée). **Renvoyer** celle de Moussa, **Révoquer** une des tiennes ;
- dans une **fenêtre privée**, ouvre le lien d'un e-mail : S05 avec le nom deviné de l'adresse. Choisis un mot de passe de 12 caractères ou plus : tu arrives connecté. Rouvre le même lien : E23 « déjà utilisé » ;
- **Inviter** en mode *créer le compte* : E24 montre le mot de passe temporaire. Copie-le, coche la case, ferme. Connecte-toi avec ce compte en fenêtre privée : S07 t'oblige à le changer ;
- fiche de **Kofi Diallo** → **Réinitialiser le mot de passe** → *envoyer un lien* : l'e-mail arrive, le lien ouvre S04. Puis essaie *mot de passe temporaire* : E24 ;
- **Suspendre** Kofi avec « Prévenir par e-mail » : e-mail de suspension dans Mailpit. Puis **Réactiver** ;
- passe en **EN** et en **clair** sur S25 et S27.

Puis dis-moi « vérifie U3a ».

- [x] Étape U3a OK (vérifié le 25/12 : e-mail d’invitation reçu dans Mailpit via `MAIL_MAILER=mailpit`)

### U3b — Import CSV et actions groupées

**Ce qui change** (maquette : Pages/Users importer, Actions groupées) :
- **S26 « Importer »** (bouton de la liste Utilisateurs, droit `users.import`) : choisis un fichier CSV. La fenêtre s'ouvre à l'étape *Vérification* : colonnes reconnues, lignes prêtes, lignes ignorées avec leur motif. Ensuite, envoie une invitation à chacun ou crée les comptes sans invitation. Le modèle CSV se télécharge depuis la fenêtre (D-057 : 1 000 lignes et 2 Mo au plus) ;
- **E22** : le toast « N utilisateurs importés » propose « Télécharger le rapport » des lignes ignorées ;
- **Actions groupées** (cases de la liste) :
  - *Attribuer un rôle* ;
  - *Suspendre* : ton compte et les comptes non actifs sont exclus, et la fenêtre le dit ;
  - *Désactiver* : motif de départ obligatoire, ton compte est exclu ;
- *Changer d'équipe* affiche la fenêtre de la maquette, mais son envoi annonce « Bientôt » : les équipes arrivent au lot U4.

**Pas de changement de base ni de `.env`.** Le nouveau droit `users.import` est accordé d'office au super administrateur.

**Attention : relance `bun run dev`.** Les contrats ont changé : sans relance, la page reste noire.

**À faire** :
1. Arrête `bun run dev` (Ctrl+C).
2. Dans `apps\backend` :
   ```powershell
   cargo test
   bun run check
   bun run types:check
   ```
   Attendu : 119 tests Rust ; 0 liste en dur, 795 clés ; types sans erreur.
3. À la racine :
   ```powershell
   bun run test:ui
   bun run test:tokens
   ```
   Attendu : 81 tests UI et 55 contrastes.
4. Relance `bun run dev`.

**Essai dans le navigateur** (connecté avec `admin@example.com` / `password`) :
- crée un fichier `essai.csv` avec ces lignes :
  ```
  prenom;nom;email;poste;equipe;role
  Aya;Koné;aya.kone@exemple.ci;Comptable;Finance;Comptable
  Kofi;Diallo;kofi.diallo@mzgroupe.ci;Comptable;Finance;Comptable
  Inès;Yao;ines.yao@exemple.ci;Comptable senior;Finance;
  Paul;Aka;paul.aka@exemple.ci;Comptable;Financ;
  ```
- Utilisateurs → **Importer** → choisis `essai.csv` : « 1 ligne prête · 3 lignes ignorées ». Les motifs attendus : email déjà utilisé, poste « Comptable senior » absent des Postes, équipe « Financ » inconnue (Finance ?) ;
- **Importer 1 utilisateur** : toast « 1 utilisateur importé ». « Télécharger le rapport » donne un CSV des 3 lignes ignorées, et l'e-mail d'invitation d'Aya arrive dans http://localhost:8026 ;
- coche ton compte, Kofi et Fatou → **Suspendre** : la fenêtre exclut ton compte et Fatou (invitée) et ne suspend que Kofi. Choisis un motif et valide. Puis **Réactiver** Kofi depuis sa fiche ;
- coche deux comptes → **Attribuer un rôle** : cherche un rôle, l'encadré dit qui le reçoit ;
- coche ton compte et un compte actif → **Désactiver** : motif de départ obligatoire, ton compte est exclu ;
- **Changer d'équipe** : choisis une équipe et valide → toast « Bientôt » ;
- passe en **EN** et en **clair** sur S26 et les fenêtres groupées.

Puis dis-moi « vérifie U3b ».

- [ ] Étape U3b OK

### U3c — Fiche utilisateur fidèle à la maquette

**Ce qui change** (maquette : Pages/Users · Fiche, Profil, Équipes, Sessions, Activité, Réinitialiser le mot de passe, Suspendre) :
- **En-tête** : le fil commence par « Administration › », la ligne sous le nom affiche l'équipe et « 2FA activée », et les rôles suivent l'ordre où ils ont été attribués ;
- **Carte de droite sur tous les onglets** : double authentification, « Mot de passe · Changé il y a 42 jours », sessions actives, équipe ;
- **Profil** : astérisque rouge sur les champs obligatoires, téléphone espacé (« +225 07 08 09 10 11 »), carte « Champs personnalisés » en lecture seule (un clic annonce « Bientôt »), Compte avec « Créé le … par … (invitation) » et « Invitation acceptée » ;
- **Nouvel onglet Équipes** : l'équipe, le rôle dans l'équipe et le rôle hérité. « Ajouter à une équipe » et « Voir l'équipe » annoncent « Bientôt » ;
- **Rôles** : le rôle hérité de l'équipe porte la pastille « Hérité · se retire depuis l'équipe » ;
- **Sessions** : « Ouverte aujourd'hui à … », « Active maintenant », ville, et historique en tableau (« Réussie · 2FA ») ;
- **Activité** : bouton « Ouvrir le journal d'audit » (« Bientôt ») et pied « … filtré sur Kofi Diallo » ;
- **Réinitialiser** : case « Réinitialiser aussi la double authentification » (« Bientôt ») ;
- **Suspendre** : dates de réactivation (« Automatique le … »), case « Déconnecter immédiatement ses N sessions » cochée et figée, « Prévenir par email » coché par défaut, rappel pour un responsable d'équipe.

Équipes, double authentification, âge du mot de passe, villes et champs personnalisés viennent de la maquette (D-116), réunis dans `users/mockup.rs` jusqu'à U4 et à la phase 2FA.

**Attention 1 : la base est recréée.** Les données de démonstration de Kofi ont été enrichies : invitation acceptée, une session Chrome, l'application iOS, des connexions réussies et échouées, son activité, sa langue et son fuseau. `migrate:fresh` **efface toutes les données de ta base `laravel`**, puis remet les comptes de démonstration.

**Attention 2 : relance `bun run dev`.** Les contrats ont changé.

**À faire** :
1. Arrête `bun run dev` (Ctrl+C).
2. Dans `apps\backend` :
   ```powershell
   cargo run -- migrate:fresh --seed
   cargo test
   bun run check
   bun run types:check
   ```
   Attendu : 120 tests Rust ; 0 liste en dur, 843 clés ; types sans erreur.
3. À la racine :
   ```powershell
   bun run test:ui
   bun run test:tokens
   ```
   Attendu : 83 tests UI et 55 contrastes.
4. Relance `bun run dev`.

**Essai dans le navigateur** (connecté avec `admin@example.com` / `password`) :
- ouvre la fiche de **Kofi Diallo**, puis passe sur chacun des cinq onglets : la carte de droite reste affichée ;
- **Équipes** : ligne Finance, 9 membres, Responsable, rôle hérité Comptable ;
- **Sessions** : Chrome · Windows « Active maintenant », Application iOS, et 5 tentatives dont 2 échecs depuis Lagos ;
- **Réinitialiser le mot de passe** : coche « Réinitialiser aussi la double authentification » → toast « Bientôt » et la case se décoche. Ferme sans envoyer ;
- **Suspendre** : ouvre « Réactivation » (des dates), lis le rappel « Kofi est responsable de l'équipe Finance », puis ferme sans envoyer ;
- passe en **EN** et en **clair**.

Puis dis-moi « vérifie U3c ».

- [x] Étape U3c OK

### U3d — Photo de profil et fenêtres de la fiche

**Ce qui change** (maquette : Photo de profil, Fiche · Ajouter un rôle, Retirer un rôle, Déconnecter les sessions, Ajouter à une équipe, Réinitialiser · Mot de passe temporaire, Mot de passe temporaire E24) :
- **Photo de profil** : un bouton appareil photo sur l'avatar de la fiche ouvre une fenêtre (dépôt ou choix d'un fichier JPG, PNG ou WebP de 2 Mo au plus, aperçu, « Retirer la photo »). La photo s'affiche dans la fiche, la liste des utilisateurs et le menu du compte. Chaque changement est inscrit au journal ;
- **Ajouter un rôle** : recherche, plusieurs rôles cochés à la fois, « N perm. » par rôle et résumé des permissions gagnées ;
- **Retirer un rôle** : la confirmation compte les permissions que Kofi perdra ;
- **Déconnecter les sessions** : la confirmation nomme les appareils (« Chrome · Windows et Application iOS ») ;
- **Ajouter à une équipe** : choix de l'équipe et du rôle (membre ou responsable), rôle par défaut hérité et permissions gagnées. Le bouton « Ajouter à l'équipe » annonce « Bientôt » (les équipes arrivent en U4) ;
- **Mot de passe temporaire (E24)** : titre « Mot de passe temporaire de Kofi Diallo », nombre de sessions fermées, case « J'ai copié ou transmis ce mot de passe ».

Les rôles de démonstration ont maintenant de vraies permissions (par exemple RH : voir, créer, modifier et importer des utilisateurs), donc les nombres diffèrent de la maquette.

**Attention 1 : la base est recréée.** La table `users` reçoit la colonne `avatar_path` et les rôles de démonstration reçoivent leurs permissions. `migrate:fresh` **efface toutes les données de ta base `laravel`**. Si tu n'as pas encore fait U3c, un seul `migrate:fresh` sert aux deux.

**Attention 2 : relance `bun run dev`.** Les contrats ont changé.

**À faire** :
1. Arrête `bun run dev` (Ctrl+C).
2. Dans `apps\backend` :
   ```powershell
   cargo run -- migrate:fresh --seed
   cargo test
   bun run check
   bun run types:check
   ```
   Attendu : 121 tests Rust ; 0 liste en dur, 895 clés ; types sans erreur.
3. À la racine : `bun run test:ui`. Attendu : 83 tests UI.
4. Relance `bun run dev`.

**Essai dans le navigateur** (connecté avec `admin@example.com` / `password`, fiche de **Kofi Diallo**) :
- clique l'appareil photo sur l'avatar, choisis une image, puis Enregistrer : toast « Photo de Kofi enregistrée. » et la photo s'affiche. Rouvre la fenêtre, puis « Retirer la photo » : les initiales reviennent ;
- **Rôles et permissions** → « Ajouter un rôle » : coche RH, lis « + 3 permissions », puis Annuler. Sur la ligne Manager, clique l'icône de retrait, lis le message, puis Annuler ;
- carte de droite → « Déconnecter toutes les sessions » : lis la liste des appareils, puis Annuler ;
- **Équipes** → « Ajouter à une équipe » : choisis « Ressources humaines » (« Rôle par défaut hérité : RH · + 3 permissions »), puis « Ajouter à l'équipe » : toast « Bientôt » ;
- **Réinitialiser le mot de passe** → « Générer un mot de passe temporaire » → « Générer le mot de passe » : la fenêtre E24 s'ouvre, et « Terminé » ne s'active qu'une fois la case cochée.

Puis dis-moi « vérifie U3d ».

- [x] Étape U3d OK

### U5 — Naviguer en tant que (M91) et accueil vu par Ibrahim (M90)

**Ce qui change** (maquette : Pages/Users · Naviguer en tant que, Pages/Accueil · En tant qu'Ibrahim Sow) :
- « Naviguer en tant que » (menu ⋯ d'une ligne de la liste) ouvre maintenant une fenêtre de confirmation : ses droits, tout est tracé, retour en un clic, et les limites (impossible sur un super-administrateur ou pendant une impersonation) ;
- pendant l'impersonation, un bandeau sombre en haut de chaque page indique la personne, son rôle et son équipe, le compte d'origine, l'heure de début, et propose « Revenir à mon compte » ;
- « Revenir à mon compte » te ramène sur la page d'où tu étais parti (la liste, avec ta recherche). Le début et la fin sont inscrits au journal et visibles dans l'onglet Activité de la fiche ;
- l'accueil `/app` affiche « Bonjour {prénom} », la date, l'équipe, « Mes raccourcis » et « Mes tâches du jour ». Raccourcis et tâches sont des données de maquette : un clic annonce « Bientôt ».

### R1 — Rôles et permissions (nouveau module `rbac`)

**Ce qui change** (maquette : Pages/Roles · Liste, Éditeur, Comparaison, Nouveau rôle, Dupliquer, Copier depuis un rôle) :
- l'administration des rôles quitte le module `users` pour le nouveau module `rbac` (D-063). L'entrée « Rôles » de la barre latérale ouvre `/admin/roles` ;
- **Liste** : recherche, filtre par type, nombre d'utilisateurs, barre des permissions « n / total », dernière modification (date et auteur), menu ⋯ (Modifier, Dupliquer, Comparer, Supprimer). Le total vient du catalogue réel (16 droits aujourd'hui), pas des 36 de la maquette ;
- **Éditeur** : nom et description, grille des permissions par module (case de groupe, une case par action, une portée par ligne : ses données / son équipe / tout), ligne « Autres droits », panneau « En clair », carte des titulaires, barre d'enregistrement avec le nombre de modifications ;
- **Nouveau rôle**, **Dupliquer** et **Copier depuis un rôle** (aperçu avant d'appliquer, rien n'est enregistré avant « Enregistrer ») ;
- **Comparer deux rôles** : deux listes, bouton d'échange, interrupteur « Uniquement les différences » ;
- le droit « Gérer les rôles » devient `rbac.manage`. Attribuer des rôles devient `rbac.assign` ;
- le rôle Administrateur reste en lecture seule ; le Lecteur garde son nom, mais ses droits se modifient. Un rôle encore attribué ne se supprime pas.

**Attention 1 : la base est recréée.** Les rôles de démonstration reçoivent leurs descriptions, leurs portées et leurs dernières modifications datées. `migrate:fresh` **efface toutes les données de ta base `laravel`**. Un seul `migrate:fresh` sert à U5 et R1.

**Attention 2 : relance `bun run dev`.** Les contrats ont changé.

**À faire (U5 et R1 ensemble)** :
1. Arrête `bun run dev` (Ctrl+C).
2. Dans `apps\backend` :
   ```powershell
   cargo run -- migrate:fresh --seed
   cargo test
   bun run check
   bun run types:check
   ```
   Attendu : 125 tests Rust ; 0 liste en dur, 1030 clés ; types sans erreur.
3. À la racine : `bun run test:ui`. Attendu : 83 tests UI.
4. Relance `bun run dev`.

**Essai U5** (connecté avec `admin@example.com` / `password`) :
- **Utilisateurs** → menu ⋯ d'**Ibrahim Sow** → « Naviguer en tant que » : lis la fenêtre, puis « Naviguer en tant qu'Ibrahim » ;
- tu arrives sur « Bonjour Ibrahim » avec le bandeau. Clique un raccourci : toast « Bientôt » ;
- « Revenir à mon compte » : tu reviens sur la liste des utilisateurs. La fiche d'Ibrahim, onglet Activité, montre le début et la fin.

**Essai R1** :
- **Rôles** : lis la liste (Manager modifié par Awa Mensah, etc.) ;
- ouvre **Comptable**, coche « Importer des utilisateurs » : la portée passe à « Tout » (ce droit n'existe qu'à l'échelle de toute l'organisation), « En clair » se met à jour, la barre compte les modifications. Clique Enregistrer ;
- « Copier depuis un rôle » → Lecteur : lis l'aperçu, Appliquer, puis Annuler dans la barre ;
- « Supprimer » : toast rouge (rôle attribué à 2 utilisateurs). « Dupliquer » → « Comptable (copie) » : tu arrives dans l'éditeur de la copie, que tu peux supprimer ;
- « Nouveau rôle » → nom, « Copier un rôle existant » → RH → « Créer et configurer » ;
- « Comparer deux rôles » : change un rôle, échange les deux, active « Uniquement les différences ».

Puis dis-moi « vérifie U5 » et « vérifie R1 ».

- [ ] Étape U5 OK
- [ ] Étape R1 OK

### S1 — Interactions du shell et œil du mot de passe

**Ce qui change** (maquette : Pages/Interactions · Tooltip sidebar, Déconnexion, Notifications, Menu utilisateur, Recherche Ctrl K, et la planche « Champ mot de passe · Afficher / masquer ») :
- **Œil du mot de passe** : sur Connexion, Nouveau mot de passe, Changer le mot de passe et Accepter une invitation, l'icône œil affiche ou masque le mot de passe. Le champ se masque à nouveau à l'envoi du formulaire ;
- **Déconnexion** : l'icône de la barre latérale et « Se déconnecter » du menu de l'avatar demandent maintenant confirmation (« Se déconnecter ? ») ;
- **Notifications** : la cloche ouvre le panneau « Notifications · 3 non lues ». Les notifications sont celles de la maquette, visibles seulement dans l'espace d'administration. « Tout marquer comme lu », les préférences, une ligne et « Voir tout dans le journal d'audit » annoncent « Bientôt » ;
- **Recherche Ctrl K** : Ctrl K, ou un clic dans « Rechercher… », ouvre la palette.
  - Actions : Suspendre un utilisateur…, Inviter des utilisateurs.
  - Pages : les onglets de ta barre, plus les filtres de statut de la liste et « Journal d'audit · suspensions », qui annonce « Bientôt ».
  - Utilisateurs : les vrais comptes, cherchés par nom, e-mail ou statut.
  - Flèches pour choisir, Entrée pour ouvrir, Échap pour fermer ;
- la bulle d'aide de la barre latérale et le menu de l'avatar existaient déjà et sont conformes.

Pas de changement de base de données : **pas de `migrate:fresh`**.

**Attention : relance `bun run dev`.** Les contrats ont changé.

**À faire** :
1. Arrête `bun run dev` (Ctrl+C).
2. Dans `apps\backend` :
   ```powershell
   cargo test
   bun run check
   bun run types:check
   ```
   Attendu : 130 tests Rust ; 0 liste en dur, 1070 clés ; types sans erreur.
3. À la racine : `bun run test:ui`. Attendu : 87 tests UI.
4. Relance `bun run dev`.

**Essai dans le navigateur** :
- page de connexion : tape un mot de passe, clique l'œil (le mot de passe apparaît, l'icône devient barrée), reclique, puis connecte-toi avec `admin@example.com` / `password` ;
- survole les icônes de la barre latérale : une bulle donne leur nom ;
- clique la cloche : lis le panneau, puis clique « Tout marquer comme lu » : toast « Bientôt » ;
- Ctrl K, tape `susp` : action « Suspendre un utilisateur… », pages « Utilisateurs · filtre Suspendu » et « Journal d'audit · suspensions », compte **Yao Kouassi**. Tape `kofi`, puis Entrée : la fiche de Kofi s'ouvre. Ctrl K, `invit`, puis Entrée : la fenêtre « Inviter des utilisateurs » s'ouvre ;
- menu de l'avatar → « Se déconnecter » : la confirmation s'ouvre ; Annuler. Puis l'icône du bas de la barre latérale → « Se déconnecter » : retour à la connexion.

Puis dis-moi « vérifie S1 ».

- [ ] Étape S1 OK

---

### R2 — Autres droits, portées, comparaison et pagination des rôles

**Ce qui change** (maquette mise à jour et validée, page « 09 · Rôles & Audit ») :
- **Éditeur d'un rôle** :
  - chaque module a une section **« Autres droits »**, à part des colonnes Voir, Créer, Modifier, Supprimer, Exporter et Approuver. Chaque droit y est une case avec sa ressource dessous, et il garde la portée de sa ressource ;
  - le menu de portée montre une icône : Ses données (personne), Son équipe (groupe), Tout (globe, champ teinté de rouge). « Aucune » a un tiret ;
  - la barre du bas dit « 1 permission modifiée · pas encore enregistrée ». Quand le nom ou la description change aussi, elle dit « n modifications » ;
- **Comparaison** :
  - fil d'Ariane « Administration › Rôles › Comparer deux rôles » ;
  - une ligne « Autres droits » par module, avec « Aucun » quand le rôle n'en a pas ;
  - les lignes qui diffèrent sont en rouge pâle ;
- **Nouveau rôle** : des textes d'exemple dans le nom (« Ex. : Comptable fournisseurs ») et la description ;
- **Listes** :
  - la liste des rôles est paginée par le serveur (15 par page, « 1–13 sur 13 rôles »). La recherche et le filtre Type passent dans l'adresse (`?search=…&kind=system|custom`) ;
  - sur les listes des rôles et des utilisateurs, les boutons de page restent affichés même s'il n'y a qu'une page (‹ et › grisés) ;
- la description de démo du rôle Manager devient « Valide les factures et les paiements de son équipe. ». Elle ne s'applique qu'à une base neuve ; dans ta base, tu peux la modifier dans l'éditeur.

Pas de changement de base de données : **pas de `migrate:fresh`**.

**Attention : relance `bun run dev`.** Les contrats ont changé.

**À faire** :
1. Arrête `bun run dev` (Ctrl+C).
2. Dans `apps\backend` :
   ```powershell
   cargo test
   bun run check
   bun run types:check
   ```
   Attendu : 131 tests Rust ; 0 liste en dur, 1078 clés ; types sans erreur.
3. À la racine : `bun run test:ui`. Attendu : 88 tests UI.
4. Relance `bun run dev`.

**Essai dans le navigateur** (connecté avec `admin@example.com` / `password`) :
- **Rôles** : en bas, « 1–13 sur 13 rôles » et le bouton 1. Tape `compt` dans la recherche : il ne reste que Comptable (« 1–1 sur 1 rôle »). Choisis le type « Système » : 2 rôles ;
- **Nouveau rôle** : les champs vides montrent les exemples ; ferme la fenêtre ;
- **Ouvre Comptable** :
  - sous les ressources d'Administration, la section « AUTRES DROITS » liste « Importer des utilisateurs », « Réinitialiser les mots de passe »…
  - le menu Portée d'Utilisateurs montre les icônes. Choisis « Tout » : le champ devient rouge pâle avec un globe, et la barre affiche « 1 permission modifiée · pas encore enregistrée ». Clique Annuler ;
- **Comparer deux rôles** :
  - le fil d'Ariane est en haut ;
  - choisis Support et RH : la ligne « Autres droits · Administration » montre « Réinitialiser les mots de passe » d'un côté, « Importer des utilisateurs » de l'autre, et elle est en rouge pâle ;
- **Utilisateurs** : en bas, le bouton 1 et les flèches grisées sont visibles.

Puis dis-moi « vérifie R2 ».

- [ ] Étape R2 OK

---

### E1 — États : liste vide, chargement, erreur d'enregistrement, suppression de rôle, accès refusé, page introuvable

Ce qui change (maquette, page « États ») :
- **Liste vide** (Utilisateurs) : « Aucun utilisateur trouvé ». La phrase reprend ta recherche et tes statuts, puis un bouton « Réinitialiser les filtres » ;
- **Chargement** : si la liste met plus de 0,2 s à arriver, des cartes et des lignes grises s'affichent à la place ;
- **Erreur d'enregistrement** : si le serveur échoue (erreur 500) ou ne répond pas pendant un enregistrement, un message rouge s'affiche (« L'enregistrement a échoué… Réessayez ») et ce que tu as saisi reste dans le formulaire ;
- **Suppression de rôle** : la fenêtre demande de taper le nom du rôle en majuscules. Un rôle encore attribué reste impossible à supprimer (RG-10) ;
- **Accès refusé (403)** : la page s'affiche dans le cadre de l'application. Elle dit quel écran est refusé, quelle permission manque et ton rôle actuel, avec « Retour au tableau de bord » et « Demander l'accès ». Ce dernier bouton affiche « Bientôt » : la demande d'accès arrive en T5-03 ;
- **Page introuvable (404)** : la page cite l'adresse demandée, avec « Page précédente » et « Retour à l'accueil ».

Pas de changement de base de données : **pas de `migrate:fresh`**.

**Attention : relance `bun run dev`.** Les contrats ont changé.

**À faire** :
1. Arrête `bun run dev` (Ctrl+C).
2. Dans `apps\backend` :
   ```powershell
   cargo test
   bun run check
   bun run types:check
   ```
   Attendu : 133 tests Rust ; 0 liste en dur, 1110 clés ; types sans erreur.
3. À la racine : `bun run test:ui`. Attendu : 89 tests UI.
4. Relance `bun run dev`.

**Essai dans le navigateur** :
- connecté avec `member@example.com` / `password`, ouvre `/admin/roles` :
  - tu vois « Erreur 403 » et « Vous n'avez pas accès aux rôles » ;
  - la phrase cite la permission manquante et ton rôle (Membre) ;
  - « Demander l'accès » affiche le message « Bientôt » ;
- ouvre `/app/nimporte-quoi` : « Cette page est introuvable », avec l'adresse dans le texte et les deux boutons. Déconnecte-toi ;
- connecté avec `admin@example.com` / `password` :
  - **Utilisateurs** : tape `zzz` dans la recherche. Tu vois « Aucun utilisateur trouvé », puis « Réinitialiser les filtres », qui remet la liste ;
  - **Rôles** : sur un rôle sans utilisateur (créé exprès si besoin), choisis ⋯ › Supprimer. Le bouton reste grisé tant que tu n'as pas tapé son nom en majuscules. Clique Annuler.

Puis dis-moi « vérifie E1 ».

- [ ] Étape E1 OK

---

### LIV-3 — Connexion, double authentification (2FA), mot de passe oublié, Mon profil

Ce qui change (maquette, pages « Connexion » à « Mon profil · M62 ») :
- **Connexion (S01)** : nouvelle page. Un mauvais mot de passe affiche le bandeau « Identifiants incorrects ». Il y a un lien « Mot de passe oublié ? ». Les boutons Google et Microsoft affichent « Bientôt » (SSO en T3-04). Après 5 essais en une minute, la connexion est bloquée 1 minute (D-059) ;
- **Code 2FA (S02)** : si ton compte a la 2FA, le mot de passe ne suffit plus. Tu saisis le code à 6 chiffres de ton application (Google Authenticator, Microsoft Authenticator…), ou un code de secours. La case « Faire confiance à cet appareil pendant 30 jours » évite de redemander le code sur ce navigateur ;
- **Mot de passe oublié (S03)** : tu saisis ton adresse e-mail. La réponse est toujours la même (« Vérifiez vos e-mails »), que le compte existe ou non. Seul un compte actif reçoit l'e-mail, et le lien reste valable 60 minutes ;
- **Nouveau mot de passe (S04)** : un lien expiré propose d'en redemander un. Après la réinitialisation, la 2FA est quand même demandée ;
- **2FA obligatoire (S06, D-117)** : dans l'éditeur d'un rôle, l'interrupteur « Exige la double authentification » oblige chaque membre de ce rôle à activer la 2FA à sa prochaine connexion (3 étapes : scanner, vérifier, codes de secours). Le réglage global arrivera avec LIV-6 ;
- **Mon profil (S60, `/account`)** : ta propre fiche, avec les onglets Profil, Mes permissions, Équipes, Sessions et Activité. Tu modifies ton nom, ton téléphone, ta langue, ton fuseau horaire et ta photo. Le poste, le site et le responsable restent gérés par un administrateur ;
- **M61 Activer la 2FA**, **M62 Gérer la 2FA** (régénérer les codes de secours ou désactiver, avec ton mot de passe ; impossible si ton rôle l'exige), **M63 Changer le mot de passe** (tes autres sessions sont fermées) ;
- les comptes de démo n'affichent plus de 2FA inventée : ce sont maintenant de vraies données.

**Base de données** : 2 nouvelles tables (`two_factor_secrets`, `two_factor_recovery_codes`) et une colonne `roles.requires_two_factor`. Lance `laravel migrate` (**pas de `migrate:fresh`**).

**Attention : relance `bun run dev`.** Les contrats ont changé.

**À faire** :
1. Arrête `bun run dev` (Ctrl+C).
2. Dans `apps\backend` :
   ```powershell
   laravel migrate
   cargo test
   bun run check
   bun run types:check
   ```
   Attendu : migration appliquée ; 148 tests Rust ; 0 liste en dur, 1225 clés ; types sans erreur.
3. À la racine : `bun run test:ui`. Attendu : 92 tests UI.
4. Relance `bun run dev`.

**Essai dans le navigateur** (garde ton téléphone avec une application d'authentification) :
- sur `/login`, tape `admin@example.com` avec un mauvais mot de passe : le bandeau « Identifiants incorrects » s'affiche. Clique Google : message « Bientôt » ;
- « Mot de passe oublié ? » : tape `member@example.com`, puis « Envoyer le lien ». Tu vois « Vérifiez vos e-mails » avec l'adresse masquée. L'e-mail arrive dans Mailpit ;
- connecte-toi avec `admin@example.com` / `password`, puis menu de ton nom › **Mon profil** :
  - le fil d'Ariane est « Mon espace › Mon profil › Profil » ;
  - dans la carte Sécurité, clique « Activer la double authentification ». Scanne le QR code avec ton téléphone, tape le code, puis « Vérifier le code ». Les 10 codes de secours s'affichent : clique « Télécharger », puis « Terminer ». La carte indique « Activée » ;
  - « Gérer la double authentification » : les deux choix (régénérer, désactiver) demandent ton mot de passe ;
  - « Changer le mot de passe » : la fenêtre a les 3 champs. Clique Annuler ;
- déconnecte-toi, puis reconnecte-toi en admin : la page « Vérification en deux étapes » demande le code. Tape-le : tu arrives dans l'admin ;
- **Rôles** › Membre : active « Exige la double authentification », puis Enregistrer. Déconnecte-toi ;
- connecte-toi avec `member@example.com` / `password` : tu arrives sur « Activez la double authentification ». Clique « Se déconnecter » en bas ;
- remets l'interrupteur du rôle Membre sur arrêt, et désactive la 2FA de l'admin dans Mon profil si tu ne veux pas la garder.

Puis dis-moi « vérifie LIV-3 ».

- [ ] Étape LIV-3 OK

---

### EA — E-mails, journal d'audit, export, demandes d'accès, méthode 2FA

Ce qui change (maquette, pages « Emails », « Audit », « Rôles · Demandes d'accès (S43) » et « Traiter une demande (M45) ») :
- **E-mails** (invitation, réinitialisation du mot de passe, compte suspendu) : mise en page de la maquette, avec carte blanche, logo de la marque (`public/images/mail-logo.png`, exporté de la maquette), police Urbanist (`public/fonts`) et bouton rouge. Les dates sont écrites en toutes lettres (« 1er janvier 2027 »). Le nom affiché vient de `APP_NAME` dans ton `.env` (mets « MZ Groupe »). Gmail ignore les polices web et affiche une police sans empattement ; Apple Mail, iOS et Outlook web affichent Urbanist ;
- **Journal d'audit (S50, `/admin/audit`)** : la vraie page remplace « Bientôt ». Tu peux chercher et filtrer par acteur, par famille d'actions (Connexions, Comptes, Sécurité, Invitations, Rôles, Demandes d'accès, Journal) et par période (30 derniers jours au départ). Le journal n'est pas modifiable ;
- **Détail (S51)** : un clic sur une ligne ouvre le panneau à droite. Il montre l'acteur, la date, l'IP, l'appareil, la ressource et les modifications (avant → après), avec un bouton pour ouvrir le rôle ou la fiche. Une modification de rôle est maintenant enregistrée droit par droit ;
- **Exporter (M50)** : le CSV pour Excel reprend les filtres en cours et propose d'inclure ou non les IP. L'export est lui-même inscrit au journal. Le PDF affiche « Bientôt » (D-119). Il faut le **nouveau droit `audit.export`** : le super administrateur l'a déjà, donne-le aux autres rôles qui en ont besoin ;
- **Demander l'accès (M06)** : sur une page « accès refusé », le bouton ouvre maintenant une fenêtre. Elle montre le droit manquant et tes rôles, avec un message facultatif. Après l'envoi, le bouton devient « Demande envoyée » ;
- **Demandes d'accès (S43, `/admin/roles/access-requests`)** : on y arrive par le bouton **« Demandes d'accès · N »** à droite de « Comparer deux rôles » dans **Rôles** (visible pour qui gère les rôles, N = demandes à traiter), ou par **Ctrl K › « Demandes d'accès »**. La cloche viendra avec T7-02. Il y a deux onglets, « À traiter » et « Traitées », plus un filtre par module ;
- **Traiter (M45)** : tu choisis un rôle qui contient le droit demandé, le plus restreint est proposé. Tu peux ajouter un message, puis « Accorder le rôle » ou « Refuser ». Un rôle super administrateur ne peut pas être accordé depuis une demande. **Accorder** exige « Gérer les rôles » **et** « Attribuer des rôles », car accorder revient à attribuer un rôle ; avec « Gérer les rôles » seul, on peut seulement refuser (D-121). L'envoi est limité à 5 demandes par minute ;
- **Méthode 2FA** : l'activation (S06 et M61) propose un choix de méthode. L'application d'authentification est active ; e-mail et SMS affichent « Bientôt » (D-118).

**Base de données** : 1 nouvelle table, `access_requests`. Lance `laravel migrate` (**pas de `migrate:fresh`**). Tes anciennes entrées « Rôle modifié » n'ont pas de détail des modifications, seules les nouvelles l'ont.

**Attention : relance `bun run dev`.** Les contrats ont changé.

**À faire** :
1. Arrête `bun run dev` (Ctrl+C).
2. Dans `apps\backend` :
   ```powershell
   laravel migrate
   cargo test
   bun run check
   bun run types:check
   ```
   Attendu : migration `create_access_requests_table` appliquée ; 163 tests Rust (nouveau binaire `audit`) ; 0 liste en dur, 1491 clés ; types sans erreur.
3. À la racine : `bun run test:ui`. Attendu : 92 tests UI.
4. Relance `bun run dev`.

**Essai dans le navigateur** :
- connecte-toi avec `member@example.com` / `password`, puis va sur `/admin/roles`. La page 403 s'affiche : clique « Demander l'accès ». La fenêtre montre « Espace d'administration · Voir » et `admin.access · depuis Rôles`. Écris un message, puis « Envoyer la demande ». Le toast affiche « Demande REQ-… envoyée » et le bouton devient « Demande envoyée ». Déconnecte-toi ;
- connecte-toi avec `admin@example.com` / `password`. va dans **Rôles** : le bouton « Demandes d'accès · 1 » est à côté de « Comparer deux rôles ». Clique-le : ta demande est dans « À traiter » (Ctrl K › « demandes » y mène aussi). Clique **Traiter** : la fenêtre propose un rôle. Clique **Refuser** (pour ne pas donner l'admin au membre) : la demande passe dans « Traitées » avec ton message ;
- **Droit d'accorder (D-121)** : crée un rôle de test avec « Espace d'administration », « Voir les rôles » et « Gérer les rôles », sans « Attribuer des rôles ». Donne-le à un compte de test, connecte-toi avec, puis ouvre une demande : « Accorder le rôle » est grisé, avec une infobulle au survol, et « Refuser » marche. Supprime ce rôle et ce compte après l'essai ;
- **Journal d'audit** : choisis l'action « Rôles », puis clique une ligne. Le panneau de détail s'ouvre ; la croix le ferme et garde les filtres ;
- modifie un droit dans un rôle de test, enregistre, puis rouvre l'entrée « a modifié le rôle » : la carte « Modifications » montre le droit avant → après ;
- **Exporter** : choisis PDF (message « Bientôt », CSV reste coché), décoche les IP, puis **Exporter** : le fichier `journal-audit-AAAA-MM-JJ.csv` s'ouvre dans Excel avec les accents corrects ;
- **Mon profil** › « Activer la double authentification » : ouvre la liste « Méthode » et clique « Code par SMS » (message « Bientôt »). Ferme la fenêtre ;
- dans Mailpit, renvoie une invitation depuis la liste des invitations, puis regarde l'e-mail : logo rouge de la maquette, police Urbanist (lettres arrondies), carte blanche, bouton rouge, date en toutes lettres.

Puis dis-moi « vérifie EA ».

- [ ] Étape EA OK

### L8 — Réinitialiser la double authentification d'un utilisateur (D-121)

Ce qui change (maquette, page 07 « Fiche · Réinitialiser la double authentification » et « Double authentification réinitialisée ») :
- **Fiche d'un utilisateur › carte Sécurité** : nouveau lien rouge « Réinitialiser la double authentification ». Il ne s'affiche que si sa 2FA est activée et que tu as le droit ;
- **Fenêtre M64** : elle rappelle que l'application et les codes de secours ne marcheront plus. Elle indique aussi s'il devra la reconfigurer à la prochaine connexion (un de ses rôles l'exige) ou s'il pourra la réactiver depuis Mon profil. La case « Déconnecter ses sessions actives » est cochée par défaut. L'action est inscrite au journal d'audit et dans l'onglet Activité ;
- **Réinitialiser le mot de passe (M23)** : la case « Réinitialiser aussi la double authentification » fonctionne maintenant (avant : « Bientôt ») ;
- **Nouveau droit `users.reset_two_factor`**, portée « Tous » uniquement : le super administrateur l'a déjà. On ne peut pas l'utiliser sur son propre compte, ni sur un super administrateur si on n'en est pas un soi-même. Il apparaît dans « Autres droits » de l'éditeur de rôle et de la fiche.

**Base de données** : rien à migrer.

**Attention : relance `bun run dev`.** Les contrats ont changé.

**À faire** :
1. Arrête `bun run dev` (Ctrl+C).
2. Dans `apps\backend` :
   ```powershell
   cargo test
   bun run check
   bun run types:check
   ```
   Attendu : 161 tests Rust (4 nouveaux dans `users`, fichier `two_factor_reset.rs`) ; 0 liste en dur, 1489 clés ; types sans erreur.
3. À la racine : `bun run test:ui`. Attendu : 92 tests UI.
4. Relance `bun run dev`.

**Essai dans le navigateur** (pendant mon essai, ta session a été fermée : reconnecte-toi) :
- connecte-toi avec `kofi.diallo@mzgroupe.ci` / `password`, puis **Mon profil** › « Activer la double authentification » et termine l'activation avec ton application. Déconnecte-toi ;
- connecte-toi en administrateur, ouvre la fiche de Kofi : dans la carte Sécurité, la 2FA est « Activée » et le lien rouge est présent. Clique-le, laisse « Déconnecter ses sessions actives » cochée, puis **Réinitialiser la 2FA**. Attendu : le toast « Double authentification de Kofi réinitialisée · sessions déconnectées : N », le statut « Désactivée », le lien disparu, « Sessions actives · 0 » ;
- onglet **Activité** de Kofi : la ligne « Double authentification réinitialisée » est là ;
- onglet **Rôles et permissions** : « Réinitialiser la double authentification » apparaît dans « Autres droits » ;
- sur ta propre fiche (`/admin/users/<ton id>`), le lien n'apparaît pas.

Puis dis-moi « vérifie L8 ».

- [ ] Étape L8 OK

---

## Étape T4a — Les équipes (LIV-4, premier lot)

Ce qui change (maquette, écrans S30, S31 et fenêtres M30 à M34) :
- **Utilisateurs › Équipes** n'est plus « Bientôt » : la liste des équipes, en grille ou en liste (le choix est mémorisé). Il faut le droit `teams.view` ;
- **Nouvelle équipe (M30)** : nom (unique), description, icône, responsable, rôle par défaut, membres. Le cadre bleu annonce combien de membres hériteront du rôle. Après la création, un toast et la carte bordée de rouge ;
- **Fiche d'une équipe (S31)** : les membres (le responsable a une couronne et ne peut pas être retiré), le rôle par défaut, l'activité récente et le lien vers le journal d'audit ;
- **Modifier (M31)**, **Ajouter des membres (M32)**, **Retirer un membre (M33, simple confirmation)**, **Supprimer l'équipe (M34, saisie du nom en majuscules)** ;
- **Icône (D-122)** : 20 suggestions, et un champ « Rechercher une icône… » qui cherche dans toute la bibliothèque Lucide. C'est notre serveur qui interroge Iconify (seul le mot cherché part sur Internet), puis il copie le dessin de l'icône choisie en base : sans Internet, les équipes gardent leurs icônes et le sélecteur affiche « Recherche indisponible ». La recherche se fait en anglais (cart, truck, school…) ;
- **Journal d'audit** : nouvelle famille « Équipes », 7 événements ;
- **5 nouveaux droits** `teams.view`, `teams.create`, `teams.update`, `teams.manage_members`, `teams.delete` (le super administrateur les a déjà).

**Pas encore** (lots T4b et T4c) : le rôle par défaut n'accorde pas encore ses droits aux membres, et l'onglet Équipes de la fiche utilisateur montre encore les données de la maquette.

**Base de données** : 2 nouvelles tables, `teams` et `team_user`, et la colonne `teams.icon_svg` (2 migrations). Lance `laravel migrate` (**pas de `migrate:fresh`**), puis `laravel db:seed teams_demo` pour les 7 équipes de la maquette. Tu peux relancer ce seeder sans risque : il saute les équipes qui existent déjà.

**Attention : relance `bun run dev`.** Les contrats ont changé.

**À faire** :
1. Arrête `bun run dev` (Ctrl+C).
2. Dans `apps\backend` :
   ```powershell
   laravel migrate
   laravel db:seed teams_demo
   cargo test
   bun run check
   bun run types:check
   ```
   Attendu : 2 migrations de plus ; 175 tests Rust (10 dans le binaire `teams`, 2 de plus dans la bibliothèque pour le nettoyage des SVG) ; 0 liste en dur, 1651 clés ; types sans erreur.
3. À la racine : `bun run test:ui`. Attendu : 93 tests UI.
4. Relance `bun run dev`.

**Essai dans le navigateur** (connecte-toi en administrateur) :
- **Utilisateurs › Équipes** : 7 équipes, de Direction à Logistique. Bascule en vue liste, puis reviens en grille ;
- **Nouvelle équipe** : dans Icône, tape « cart » : quelques icônes de panier apparaissent, choisis-en une. Tape ensuite « tableau » : « Aucune icône » (la recherche est en anglais). Reprends « cart » et garde une icône. Nom « Achats », responsable Kofi Diallo, rôle Magasinier, ajoute Yao Kouassi dans Membres. Le cadre dit « 2 membres hériteront du rôle Magasinier ». Crée. Attendu : le toast « Équipe Achats créée » et la carte Achats bordée de rouge ;
- essaie de créer une autre équipe « achats » : refus « nom déjà pris » ;
- ouvre **Achats** : Kofi a la couronne et pas de bouton Retirer. **Ajouter des membres** : coche Fatou Ndiaye, ajoute ; puis retire-la (bouton à droite de sa ligne) ;
- **Modifier** : l'icône choisie apparaît en premier dans la grille. Responsable Yao, rôle Comptable, enregistre. L'activité récente montre les changements ;
- **Voir dans le journal d'audit** : les événements de l'équipe Achats ;
- **Supprimer l'équipe** : saisis ACHATS, supprime. Attendu : retour à la liste, toast « Équipe Achats supprimée ».

Puis dis-moi « vérifie T4a ».

- [ ] Étape T4a OK

---

## Étape J1a — Les droits effectifs (LIV-2, premier lot)

Rien de nouveau à l'écran : ce lot change la façon dont le serveur calcule les droits (D-123).
- **Héritage du rôle d'équipe** : un membre d'une équipe active reçoit les droits de son rôle par défaut, en plus de ses rôles personnels. Une équipe désactivée ne donne rien. Un rôle super administrateur n'est jamais hérité.
- **Portée la plus large** : si deux rôles donnent le même droit, l'un en portée « Équipe » et l'autre en « Tous », c'est « Tous » qui compte.
- **Une fois par requête** : les droits sont calculés une seule fois par page, au lieu d'une fois par vérification.
- **D-123** : donner un rôle par défaut à une équipe, ou y ajouter des membres quand elle en a un, demande aussi le droit « Attribuer des rôles » (`rbac.assign`). Retirer un membre n'en a pas besoin.

Les portées « Équipe » et « Soi » ne filtrent pas encore les écrans : c'est le lot J1b, avec la page 404 hors portée et les vraies équipes dans la fiche utilisateur.

**Base de données** : rien à migrer.

**À faire**, dans `apps\backend` :
```powershell
cargo test
bun run check
```
Attendu : 178 tests Rust (3 nouveaux dans `teams`, fichier `rights.rs`) ; 0 liste en dur, 1652 clés.

**Essai dans le navigateur** (ton serveur, connecté en administrateur) :
- ouvre l'équipe **Support** : son rôle par défaut est « Support ». Connecte-toi ensuite avec `mariam.traore@mzgroupe.ci` / `password` (membre de Support) : elle a les droits du rôle Support en plus des siens ;
- en administrateur, retire **Rôles › Attribuer des rôles** d'un rôle de test (ou utilise un compte qui a `teams.update` sans `rbac.assign`) : dans **Modifier l'équipe**, choisir un rôle par défaut affiche « Donner un rôle par défaut à une équipe… demande aussi le droit d'attribuer des rôles ».

Puis dis-moi « vérifie J1a ».

- [ ] Étape J1a OK

---

## Étape J1b-1 — Les vraies équipes dans les écrans utilisateurs (LIV-2)

Les équipes de la maquette disparaissent des écrans utilisateurs : tout vient des équipes créées dans **Équipes**. Seules les équipes actives comptent.
- **S20** : la colonne « Équipe » montre l'équipe que la personne dirige, sinon la plus ancienne (le « +N » pour plusieurs équipes viendra avec la maquette). Le filtre Équipes filtre vraiment, et l'en-tête compte les vraies équipes.
- **Fiche › Équipes** : toutes ses équipes actives ; « Voir l'équipe » ouvre la fiche de l'équipe ; « Ajouter à une équipe » l'y fait entrer (choisir « Responsable » remplace l'ancien et demande le droit de modifier l'équipe).
- **M29 « Changer d'équipe »** : « Ajouter » garde ses équipes ; « Remplacer » les lui fait quitter, sauf celles qu'elle dirige (RG-24).
- **S25 et import CSV** : les comptes rejoignent l'équipe choisie (ou celles de leur ligne).
- **D-123** : faire entrer quelqu'un dans une équipe qui a un rôle par défaut demande aussi « Attribuer des rôles » ; pour S25 et l'import, c'est vérifié avant de créer le moindre compte.
- Le menu du compte et la recherche Ctrl K montrent aussi la vraie équipe.

**Base de données** : rien à migrer.

**À faire**, dans `apps\backend` : les contrats ont changé, **arrête puis relance `bun run dev`**. Puis :
```powershell
cargo test
bun run check
```
Attendu : 182 tests Rust (5 nouveaux dans `users`, fichier `teams.rs`) ; 0 liste en dur, 1655 clés.

**Essai dans le navigateur** (connecté en administrateur) :
- **Utilisateurs** : la colonne Équipe montre les équipes de démo ; coche **Finance** dans le filtre Équipes : seuls ses membres restent ;
- ouvre la fiche de Kofi › **Équipes** : Finance (responsable) ; clique **Voir l'équipe**, puis reviens et **Ajouter à une équipe** › Ventes : le toast confirme et Ventes apparaît ;
- coche deux comptes dans la liste › **Changer d'équipe** › Support › **Remplacer** : ils ne sont plus que dans Support (sauf une équipe qu'ils dirigent) ;
- **Inviter** une adresse de test en choisissant une équipe : le compte invité apparaît dans cette équipe.

Puis dis-moi « vérifie J1b-1 ».

- [ ] Étape J1b-1 OK

---

## Étape J1b-2 — Les portées « Équipe » et « Soi » (LIV-2)

Un droit donné en portée **Équipe** (ou **Soi**) dans **Roles · Éditeur** n'atteint plus que les membres de ses équipes (ou soi-même) :
- **Users · Liste** : la liste, les quatre indicateurs, les compteurs des filtres et des onglets ne comptent que les comptes atteints ;
- **Recherche Ctrl K** : les personnes hors portée n'apparaissent pas ;
- **Users · Fiche** (et ses onglets) : un compte hors portée répond **Page introuvable** (404), comme s'il n'existait pas ; sans le droit du tout, c'est toujours **Accès refusé** (403) ;
- les actions de la fiche (suspendre, réinitialiser le mot de passe, rôles, sessions…) suivent la portée de leur propre droit ;
- **Users · Actions groupées** : les comptes hors portée sont laissés de côté, comme un compte inéligible ; « Changer d'équipe » ne retire que des équipes que l'on gère ;
- **Users · Équipes** : seules ses équipes sont listées ; **Users · Équipe · Finance** (la fiche d'une autre équipe), **Modifier**, **Ajouter des membres** et **Retirer un membre** répondent 404 hors portée.

**Base de données** : rien à migrer. Les contrats n'ont pas changé : pas besoin de relancer `bun run dev`.

**À faire**, dans `apps\backend` :
```powershell
cargo test
```
Attendu : 185 tests Rust (3 nouveaux dans `users`, fichier `scopes.rs`).

**Essai dans le navigateur** :
- en administrateur, ouvre **Roles · Éditeur** sur le rôle de Mariam Traoré (Support) et règle **Utilisateurs › Voir** et **Équipes › Voir** sur la portée **Équipe** (ajoute ces droits s'il ne les a pas, avec l'accès à l'administration) ;
- connecte-toi avec `mariam.traore@mzgroupe.ci` / `password` : **Users · Liste** ne montre que les membres de Support (et elle) ; **Users · Équipes** ne montre que Support ;
- recopie dans la barre d'adresse l'adresse de la fiche d'un compte d'une autre équipe (par exemple celle de Kofi, `/admin/users/<id>`) : **Page introuvable** ;
- remets ensuite le rôle comme avant.

Puis dis-moi « vérifie J1b-2 ».

- [ ] Étape J1b-2 OK

---

## Étape J1b-3 — Le « +N » des équipes dans « Users · Liste »

Maquette : « Users · Liste » (Ibrahim Sow, « Technique +1 ») et le nouvel écran « Interactions · Plusieurs équipes ».
Une personne membre de plusieurs équipes actives affiche, dans la colonne « Équipe », l'équipe qu'elle dirige (sinon la plus ancienne) suivie d'une pastille **+N** ; au survol (ou au clavier), l'infobulle dit **« Aussi dans : … »**.

**Base de données** : rien à migrer. Les contrats ont changé : **arrête puis relance `bun run dev`**.

**À faire**, dans `apps\backend` :
```powershell
cargo test
bun run check
```
Attendu : 185 tests Rust ; 0 liste en dur, 1657 clés.

**Essai dans le navigateur** (en administrateur) :
- ouvre la fiche d'Ibrahim Sow › **Équipes** › **Ajouter à une équipe** › Support ;
- reviens sur **Users · Liste** : sa ligne affiche « Technique +1 » ; passe la souris sur « +1 » : « Aussi dans : Support » ;
- retire-le ensuite de Support depuis la fiche de l'équipe si tu veux revenir à l'état de démo.

Puis dis-moi « vérifie J1b-3 ».

- [ ] Étape J1b-3 OK

---

## Étape J2 — Les paramètres de l'organisation (LIV-2)

Pas d'écran nouveau : Paramètres › Général, Apparence et Authentification viendront avec leur maquette. Cette étape crée la table `settings` et fait lire aux écrans existants ce qui était écrit en dur. Sans aucun réglage enregistré, **rien ne change à l'écran**.

Ce qui lit désormais un réglage (valeur par défaut entre parenthèses) :
- la durée d'un lien d'invitation, dans « Users · Inviter » et « Users · Invitations en attente » (7 jours) ;
- l'indicatif du téléphone de « Users · Inviter » et du modèle CSV de l'import (Côte d'Ivoire, +225) ;
- la longueur minimale d'un nouveau mot de passe, et le texte « Au moins N caractères » sous les champs (12, jamais moins de 8) ;
- la langue et le thème d'un visiteur qui n'a pas encore choisi (français, sombre) ;
- la double authentification pour tous les comptes (non) : si elle est exigée, chacun est envoyé sur l'activation, et « Désactiver » est refusé.

**Base de données** : une migration nouvelle. Les contrats ont changé : **arrête `bun run dev`**, puis dans `apps\backend` :
```powershell
laravel migrate
bun run dev
```

**À faire**, dans `apps\backend` (dans un autre terminal) :
```powershell
cargo test
bun run check
```
Attendu : 192 tests Rust ; 0 liste en dur, 1659 clés.

**Essai dans le navigateur** (facultatif, puis on remet tout comme avant) :
1. Depuis la racine du projet, enregistre une durée de 14 jours et une longueur de 16 caractères :
   ```powershell
   docker compose exec postgres psql -U laravel -d laravel -c "INSERT INTO settings (key, value) VALUES ('auth.invitation_ttl_days', '14'), ('auth.password_min_length', '16');"
   ```
2. En administrateur, ouvre **Users · Liste › Inviter** : le lien est valable **14 jours**. Ouvre **Mon profil › Changer le mot de passe** : le champ dit « 16 caractères minimum » et un mot de passe de 12 caractères est refusé.
3. Remets les valeurs par défaut :
   ```powershell
   docker compose exec postgres psql -U laravel -d laravel -c "DELETE FROM settings;"
   ```

Puis dis-moi « vérifie J2 ».

- [ ] Étape J2 OK

---

## Étape J3 — Un seul format d'erreur pour l'API (LIV-2)

Pas d'écran : cela concerne l'API utilisée par l'app mobile (`/api/...`). Toute erreur y répond maintenant avec le même format :
```json
{ "error": { "key": "auth.login.failed", "code": "ERR-001", "fields": { "email": ["auth.login.failed"] } } }
```
- `key` : la clé de traduction, que l'app traduit elle-même ;
- `code` : le numéro du catalogue des erreurs (05 §6), pour le support et les tests ;
- `fields` : les erreurs champ par champ d'un formulaire (vide sinon).

Le web ne change pas : pages d'erreur et erreurs sous les champs comme avant.

**Base de données** : rien à migrer. Les contrats n'ont pas changé.

**À faire**, dans `apps\backend` :
```powershell
cargo test
bun run check
```
Attendu : 197 tests Rust ; 0 liste en dur, 1665 clés.

**Essai** (facultatif, avec `bun run dev` lancé), dans PowerShell :
```powershell
curl.exe -s -H "Accept: application/json" http://127.0.0.1:8000/api/me
curl.exe -s -H "Accept: application/json" -H "Content-Type: application/json" -d '{\"email\":\"admin@example.com\",\"password\":\"faux\",\"device_name\":\"essai\"}' http://127.0.0.1:8000/api/auth/login
```
Attendu : `{"error":{"key":"core.error.unauthenticated","code":"ERR-011","fields":{}}}`, puis `{"error":{"key":"auth.login.failed","code":"ERR-001","fields":{"email":["auth.login.failed"]}}}`.

Puis dis-moi « vérifie J3 ».

- [ ] Étape J3 OK

---

## Étape J4a — Masquage des secrets, purge des sessions, réessais des e-mails (LIV-2)

Pas d'écran nouveau. Trois mécanismes de fond :
- **Journal d'audit** : un mot de passe, un jeton, un secret ou des codes de secours qui entreraient dans le détail d'une entrée sont remplacés par `***` **avant** l'écriture en base (02 §5.2). L'écran « Audit · Détail » les montrait déjà masqués ; désormais ils ne sont plus du tout stockés.
- **Sessions** : une tâche quotidienne supprime les sessions inactives depuis plus de 120 minutes (réglage `auth.session_idle_minutes`, D-058).
- **E-mails** (invitation, réinitialisation, mot de passe oublié, suspension) : un envoi qui échoue est retenté **5 fois**, à 1, 5, 15 puis 60 minutes d'écart, puis rangé dans `failed_jobs` (D-067). Avant, c'était 3 tentatives (10 s, puis 1 min).

**Base de données** : rien à migrer. Les contrats n'ont pas changé. **Relance `bun run dev`** pour que la file d'attente connaisse le nouvel envoi.

**À faire**, dans `apps\backend` :
```powershell
cargo test
bun run check
```
Attendu : 202 tests Rust ; 0 liste en dur, 1665 clés.

**Essai dans le navigateur** (en administrateur) : **Users · Liste › Inviter** une adresse de test ; l'e-mail arrive dans Mailpit (http://localhost:8026) comme avant.

Puis dis-moi « vérifie J4a ».

- [ ] Étape J4a OK

---

## Étape J4b — Tout ce qui modifie est tracé (CA-20, LIV-2)

Pas d'écran nouveau. Le journal d'audit couvre désormais **toutes** les actions qui modifient quelque chose :
- **Blog** : créer, modifier, publier, dépublier, supprimer un article (`post.*`) ; créer, modifier, supprimer une catégorie, un tag ou un auteur (`taxonomy.updated`).
- **Déconnexion** : se déconnecter (`auth.logout`) et révoquer un jeton mobile (`auth.token_revoked`).
- Chaque module déclare sa **liste fermée** de codes d'audit (`enums/audit_codes.rs`) ; un code hors liste fait échouer les tests.
- Un **harnais de test** (`tests/audit/ca20.rs`) liste toutes les routes qui modifient, chacune « tracée » ou « exemptée avec sa raison » (préférences d'affichage, connexion, aperçu d'import…), puis appelle chaque route tracée et vérifie qu'elle écrit **exactement une** entrée. Une nouvelle route non classée fait échouer les tests.

**Base de données** : rien à migrer. Les contrats n'ont pas changé ; pas besoin de relancer `bun run dev`.

**À faire**, dans `apps\backend` :
```powershell
cargo test
```
Attendu : 205 tests Rust, dont 3 nouveaux dans `audit` (`ca20::…`).

**Essai dans le navigateur** (en administrateur) : dans le blog, crée puis publie un article ; ouvre **Audit · Journal** : les deux actions y figurent. (Elles s'affichent pour l'instant avec une phrase générique : leurs libellés viendront avec le journal du blog.)

Puis dis-moi « vérifie J4b ».

- [ ] Étape J4b OK

---

## Étapes suivantes

Suivre `docs/08_PLAN_CONSTRUCTION_NITRO.md` : étape I = LIV-1 (portage Vue), puis J à P. Le backlog `docs/09_BACKLOG_PRODUIT_NITRO.md` donne l'ordre des stories, et le journal des points d'arrêt (08 §4) doit être rempli à chaque « vérifie LIV-n ».
