# 07 — Registre des décisions · Nitro

| Champ | Valeur |
|---|---|
| Version | 0.28 |
| Date | 2026-12-25 |
| Statut | **Validé** par le porteur le 2026-12-19 (D-001 à D-106 ; D-099 *Remplacé*) |
| Sources | Échanges avec le porteur du projet, `ARCHITECTURE.md` §4, `SETUP.md`, `Maquette.pen` |

## 0. Règles de tenue

1. **Ce registre fait foi** sur tous les autres documents (D-001). Un document qui le contredit est en retard et doit être corrigé.
2. **Statuts** : *Décidé* · *Proposé* (en attente du porteur) · *Reporté* (hors v1, motif donné) · *Modifié* (toujours en vigueur, mais précisé par une décision plus récente) · *Remplacé* (n'est plus en vigueur).
3. **Une décision qui en change une autre le dit des deux côtés** : colonne « Lien » renseignée sur la nouvelle (« modifie D-xxx », « remplace D-xxx ») et sur l'ancienne (« modifiée par », « remplacée par »), avec son statut mis à jour dans la même modification.
4. On ne renumérote jamais. Une décision abandonnée garde son numéro.
5. Date = date où la décision a été prise, pas date de rédaction.
6. Une décision *Proposé* n'est jamais appliquée dans le code avant d'être passée à *Décidé*.

---

## 1. Gouvernance et méthode

| Id | Décision | Statut | Date | Lien |
|---|---|---|---|---|
| D-001 | Le registre 07 fait foi sur les documents 00 à 09, `ARCHITECTURE.md` et `SETUP.md`. | Décidé | 2026-12-19 | — |
| D-002 | **Point d'arrêt à chaque livraison** : Claude construit, compile et teste. Le porteur vérifie (« vérifie X »). La livraison suivante ne démarre pas sans sa validation, notée dans 08. | Décidé | 2026-12-06 | — |
| D-003 | **Définition de « terminé »** : le code compile ; les tests sont verts ; chaque écran existe en thème sombre et clair ; chaque action a sa destination ; l'audit est écrit ; `SETUP.md` est coché ; **le porteur a vérifié**. Une story à laquelle il manque la vérification reste « construite », pas « terminée ». | Décidé | 2026-12-19 | — |
| D-004 | Dossier de documentation dans `docs/`, fichiers numérotés 00 à 09, rédigés en français, suivis par les identifiants (RG, FR, SEC, NFR, CA, Sxx, ERR, D, Tn-nn). La couverture est contrôlée par un script qui cherche les identifiants **comme mots entiers** (leçon AGREMENTS : `NFR-001` ne doit pas compter pour `FR-001`). | Décidé | 2026-12-19 | — |
| D-005 | Nom provisoire du produit : **Nitro**. | Décidé | 2026-12-19 | — |
| D-006 | Périmètre de ce dossier : le **socle d'administration** dessiné dans la maquette. Le module blog existant est conservé et porté (D-017) mais pas reconçu. | Décidé | 2026-12-19 | — |
| D-081 | Chaque test porte un marqueur **`// couvre: FR-xxx, CA-yy`**. C'est ce que lit le script de couverture pour relier un critère d'acceptation à son test. | Décidé | 2026-12-19 | précise D-004 |
| D-082 | Le script de couverture est **`scripts/couverture.ts`**, lancé avec Bun avant chaque livraison. Identifiants comparés comme mots entiers ; les plages de décisions ne sont pas développées, car la numérotation a des trous voulus. | Décidé | 2026-12-19 | précise D-004 |
| D-083 | Les écrans à maquetter sont dessinés **lot par lot, juste avant la phase** qui les construit (TM-01 à TM-05 dans 06), pas tous d'avance. | Décidé | 2026-12-19 | précise D-042 |
| D-084 | Les **comptes du backlog** (par priorité, vague, statut) ne sont jamais écrits à la main : `scripts/couverture.ts` les calcule et vérifie le backlog (rangs, statuts, priorités, vagues, FR portés). | Décidé | 2026-12-19 | précise D-082 |

## 2. Pile technique

| Id | Décision | Statut | Date | Lien |
|---|---|---|---|---|
| D-010 | Monorepo `ESSAI_RUST_WITH_NITRO`. Back-end : **Laravel Rust 0.2**, app `apps/backend` (alias `cargo backend`), Inertia. Workspace Cargo à la racine. | Décidé | 2026-12-06 | — |
| D-011 | Front web en **React** (Inertia React, généré par `laravel new backend --rust`). | **Remplacé** | 2026-12-06 | remplacée par D-013 |
| D-012 | Mobile en **NitroUI** (Android). | **Remplacé** | 2026-12-06 | remplacée par D-014 |
| D-013 | Front web en **Vue 3 + Inertia** (adaptateur Vue, pris en charge par Laravel Rust 0.2 : `docs/inertia.md`). | Décidé | 2026-12-19 | remplace D-011 ; modifie D-022 |
| D-014 | Mobile en **React Native**, styles avec **Uniwind** (Tailwind pour React Native). Cible : Android d'abord. | Décidé | 2026-12-19 | remplace D-012 |
| D-015 | Mobile sous **Expo** (*development build*, pas Expo Go) plutôt qu'en React Native nu. Raison : outillage Android plus simple sous Windows. Uniwind fonctionne dans les deux cas. | Décidé | 2026-12-19 | — |
| D-016 | Le mobile passe par l'**API à jetons** (`protected_api`) et utilise les types de `packages/contracts`. Il n'utilise pas Inertia. | Décidé | 2026-12-06 | — |
| D-017 | **Porter en Vue les pages React existantes** (core, auth, users, blog) avant de construire les nouveaux écrans. Pendant le portage, aucune nouvelle page React n'est créée. | Décidé | 2026-12-19 | conséquence de D-013 |
| D-018 | Front web : **Tailwind CSS v4** avec les jetons de la maquette (accent `#FF1616`, Urbanist, thèmes sombre/clair). Composants de base sur **Reka UI** (shadcn-vue), sans texte en dur. | Décidé | 2026-12-19 | — |
| D-019 | PostgreSQL en Docker sur le port **5433** (5432 est pris par un autre projet). | Décidé | 2026-12-06 | — |
| D-107 | Les **composants de base** du web (atomes et molécules de 04 §4, sur Reka UI) vivent dans le paquet **`packages/ui`** (`@app/ui`), pas dans le module `core`. Le paquet n'importe aucun module, n'appelle pas le serveur et n'écrit aucun texte : textes et listes arrivent en props. Il a ses propres tests de composants (`vp test`, happy-dom). `core/ui` garde la coque et les enveloppes qui connaissent Inertia. | Décidé | 2026-12-24 | précise D-018 ; corrige 02 §7 et 04 §4 (`core/ui/base`) |

## 3. Architecture du back-end

| Id | Décision | Statut | Date | Lien |
|---|---|---|---|---|
| D-020 | **Monolithe modulaire** : `core` n'importe aucun module ; `auth` n'importe que `core` ; toute autre dépendance entre modules est déclarée et vérifiée par un test d'architecture. Seul `bootstrap/` importe tout. | Décidé | 2026-12-06 | — |
| D-021 | **Rôles en base** : tables `roles`, `role_user`, `role_capability` (nom du droit en texte). Les droits sont déclarés dans le code de chaque module (`CapabilityCatalog`). Un rôle `is_super` a tous les droits. `core` vérifie via le contrat `Authorizer`, implémenté par `auth`. | **Modifié** | 2026-12-07 | modifiée par D-032, précisée par D-089 |
| D-022 | Les pages front vivent **dans les modules** (`src/modules/<m>/ui/pages/`). Un test maison remplace le contrôle d'existence de page de Laravel Rust. | **Modifié** | 2026-12-06 | modifiée par D-013 : fichiers `.vue` |
| D-023 | Deux zones d'interface, **app** et **admin**. Pas de site public. | **Modifié** | 2026-12-06 | modifiée par D-097 : zone **site** publique, dont la vitrine `/` |
| D-024 | Toute mutation passe par une **policy avant la validation** (`#[validate(authorize(...))]`). Une action = un cas d'usage : elle n'appelle pas d'autre action et ne fait pas d'effet de bord. Elle émet un événement ; les listeners s'occupent des mails, notifications et webhooks. | Décidé | 2026-12-06 | — |
| D-025 | **Contrats par module** (`contracts.rs`, specta) exportés par `laravel contracts:export` vers `packages/contracts/src/generated.ts`. Un test vérifie que le fichier est à jour. Valable pour Vue et pour React Native. | Décidé | 2026-12-11 | — |
| D-026 | Effets de bord (mails, SMS, webhooks) traités par une **queue** (driver base de données, table `jobs` déjà présente dans `core`). **Bloquant pour la v1** : l'invitation est le premier mail. | Décidé | 2026-12-19 | — |
| D-027 | Assemblage dans `src/bootstrap/{config,routes,middleware,console,contracts,seeders,testing}/`. Tests en `tests/<module>/main.rs`. Migrations et seeders rangés dans leur module. | Décidé | 2026-12-18 | — |
| D-060 | **Workspace Bun à la racine** (`apps/backend`, `apps/mobile`, `packages/*`). `apps/backend` passe de npm à Bun : `package-lock.json` est supprimé. | Décidé | 2026-12-19 | — |
| D-061 | **L'audit est écrit dans la transaction de l'action**, via le contrat `AuditLog`, et non par un événement : soit l'entrée et la mutation sont toutes deux écrites, soit aucune (RG-18). | Décidé | 2026-12-19 | précise D-024 |
| D-062 | Ce dont `auth` a besoin dans les autres modules passe par des **traits de `core`** (`TeamDirectory`, `AuditLog`, `SettingsReader`), implémentés par un module et injectés, comme `Authorizer`. | Décidé | 2026-12-19 | précise D-020 |
| D-063 | Nouveaux modules `teams`, `rbac`, `audit`, `settings`, `integrations`, `notifications`. L'administration des rôles quitte `users` pour `rbac`. Dépendances autorisées : 02 §4.2. | Décidé | 2026-12-19 | — |
| D-064 | Paquets partagés **`@app/i18n`** (fr.json et en.json) et **`@app/tokens`** (`theme.css` Tailwind 4, sombre et clair), lus par Vue et par Uniwind. | Décidé | 2026-12-19 | — |
| D-065 | Mobile : **Expo SDK 58** (React Native 0.88), Expo Router, TanStack Query, i18next, expo-secure-store. Uniwind est figé à sa création, en *development build* (pas d'Expo Go). Première tâche : un écran de démonstration. | Décidé | 2026-12-19 | précise D-014, D-015 |
| D-066 | SSO mobile : navigateur système → callback serveur → **code à usage unique (60 s)** renvoyé par lien profond `nitro://auth` → échange contre un jeton d'accès. | Décidé | 2026-12-19 | précise D-033 |
| D-067 | Queue `database`, **5 tentatives** avec délai croissant (1, 5, 15, 60 min), puis `failed_jobs` et notification aux administrateurs des intégrations. Driver `sync` en test. | Décidé | 2026-12-19 | précise D-026 |
| D-068 | Web : `vue-i18n` pour les traductions, `@tiptap/vue-3` pour l'éditeur du blog, `vue-tsc` pour la vérification de types. | Décidé | 2026-12-19 | précise D-013 |
| D-069 | API mobile versionnée **`/api/v1`**. Erreurs en JSON `{error: {key, code, fields}}`, pagination `{data, meta}`. | Décidé | 2026-12-19 | — |
| D-075 | Invitations, profils (poste, site) et historique des suspensions dans le module **`users`**. `auth` ne garde que `users.status`, pour que ses tables ne pointent vers aucun module autre que `core` (05 §1.1). | Décidé | 2026-12-19 | précise D-020, D-063 |
| D-076 | Renommage des droits existants : `users.create` → `users.invite`, `users.delete` supprimé (D-052), `roles.manage` → `rbac.manage`. La liste fermée des droits est 05 §4. | Décidé | 2026-12-19 | précise D-021 |
| D-077 | Énumérations stockées en **texte + contrainte `CHECK`**, pas en type `enum` PostgreSQL. | Décidé | 2026-12-19 | — |
| D-078 | Paramètres en **clé/valeur `jsonb`** (table `settings`). Clés, types, bornes et valeurs par défaut déclarés dans le code. | Décidé | 2026-12-19 | — |
| D-079 | Valeurs des champs personnalisés dans **une seule table** `custom_field_values(champ, entité)`, sans clé étrangère vers l'entité, nettoyées par les actions de suppression. | Décidé | 2026-12-19 | — |
| D-080 | Tant qu'aucune donnée réelle n'existe, **on modifie les migrations existantes** et on recrée la base (`migrate:fresh --seed`). Après la première mise en service, uniquement des migrations d'ajout. | Décidé | 2026-12-19 | — |

## 4. Produit (issu de la maquette)

| Id | Décision | Statut | Date | Lien |
|---|---|---|---|---|
| D-030 | **Une seule organisation** par instance. Le multi-tenant est reporté. | Décidé | 2026-12-18 | — |
| D-031 | Un utilisateur peut avoir **plusieurs rôles**. | Décidé | 2026-12-18 | — |
| D-032 | Chaque droit accordé à un rôle a une **portée** : `propres`, `équipe`, `tout`. `role_capability` reçoit une colonne `scope`. | Décidé | 2026-12-18 | modifie D-021 |
| D-033 | **SSO Google et Microsoft**, avec le module natif `laravel::auth::social`. Un compte SSO doit correspondre à un utilisateur existant ou invité : pas d'inscription libre. | Décidé | 2026-12-18 | — |
| D-034 | **2FA par application TOTP** avec codes de secours, activable par l'utilisateur et rendue obligatoire par paramètre. Laravel Rust 0.2 n'a pas de 2FA natif : elle est construite dans `auth`. | Décidé | 2026-12-18 | voir D-053 |
| D-035 | Langue = simple **choix FR/EN** dans l'interface. Pas de paramétrage multilingue des contenus. | Décidé | 2026-12-18 | voir D-036 |
| D-036 | Laravel Rust 0.2 n'a pas de locale, et ses messages de validation sont des littéraux. Le serveur renvoie donc des **clés de traduction** (ex. `validation.email.taken`) au lieu de phrases ; Vue (vue-i18n) et le mobile les traduisent. Les messages déjà écrits en français (étapes E, F) sont convertis pendant le portage. | Décidé | 2026-12-19 | précise D-035 |
| D-037 | **Thèmes sombre et clair**. Chaque écran existe dans les deux dans la maquette et dans l'app. Exception : la page Branding, à couleurs fixes. | Décidé | 2026-12-18 | — |
| D-038 | Référentiels du socle : **Postes, Sites, Motifs de suspension**. Une valeur utilisée se désactive, elle ne se supprime pas ; son code se verrouille. | **Modifié** | 2026-12-18 | modifiée par D-086 |
| D-039 | **Champs personnalisés** sur Utilisateur et Équipe : 6 types, obligatoire ou non, visibilité par rôles. | **Modifié** | 2026-12-18 | précisée par D-090 |
| D-040 | Un **rôle par défaut d'équipe** est hérité par les membres. Il n'est pas retirable depuis la fiche utilisateur. | Décidé | 2026-12-18 | — |
| D-041 | Supprimer une équipe exige de **saisir son nom en majuscules**. | Décidé | 2026-12-18 | — |
| D-042 | **Aucune action décorative** : chaque bouton a sa destination, et chaque icône sans libellé a une infobulle. L'inventaire « Actions et destinations » de la maquette (47 lignes) sert de référence au document 03. | Décidé | 2026-12-18 | — |
| D-043 | Intégrations **SMTP, SMS, Teams, Slack, clés API, webhooks**. En v1, le SMTP est réel (driver `log` en local). SMS, Teams et Slack passent par une interface avec un **adaptateur simulé**, et les vrais fournisseurs sont branchés plus tard. | Décidé | 2026-12-19 | — |
| D-044 | L'**impersonation** (déjà construite à l'étape E) n'apparaît pas dans la maquette. Proposition : la garder, l'ajouter à la maquette (menu de ligne, bandeau « Vous naviguez en tant que… »), l'interdire sur un rôle super et la tracer dans l'audit. | Décidé | 2026-12-19 | lié à D-042 |
| D-045 | **Demande d'accès** depuis un écran 403 : un message facultatif, une notification aux détenteurs de `rbac.manage`, et le traitement se fait en attribuant un rôle. | Décidé | 2026-12-18 | — |
| D-046 | L'accueil de la zone admin est un **tableau de bord**, avec notifications et palette de commandes. | Décidé | 2026-12-18 | — |
| D-047 | Portée `équipe` = membres de **toutes** les équipes de l'utilisateur, plus lui-même (RG-06). | Décidé | 2026-12-19 | — |
| D-048 | **Garde-fous d'administration** : il reste toujours au moins un super-administrateur actif ; personne ne peut se suspendre ni retirer ses propres droits d'administration (RG-08, RG-09). | Décidé | 2026-12-19 | — |
| D-049 | Un rôle attribué (directement ou comme rôle par défaut d'une équipe) **ne peut pas être supprimé** (RG-10). | Décidé | 2026-12-19 | — |
| D-050 | Les invitations expirent au bout de **7 jours** par défaut, durée réglable dans Paramètres › Authentification (RG-15). | Décidé | 2026-12-19 | — |
| D-051 | Les modules du socle ne se désactivent pas. Désactiver un module métier masque ses écrans sans retirer ses droits des rôles (RG-20). | Décidé | 2026-12-19 | — |
| D-052 | **Pas de suppression définitive de compte en v1** : un compte se suspend. Le droit à l'effacement est traité plus tard. | **Modifié** | 2026-12-19 | précisée par D-085 |
| D-053 | La 2FA (D-034) est construite avec la crate **`totp-rs`**. Les secrets sont chiffrés avec la clé de l'application, les codes de secours sont stockés en empreinte. | Décidé | 2026-12-19 | précise D-034 |
| D-054 | **Mobile v1 = usage personnel et consultation** : connexion (mot de passe, SSO, 2FA), profil et préférences, annuaire des utilisateurs et des équipes selon les droits, notifications, écran 403 avec demande d'accès. Toute l'administration reste sur le web (01 §5.10). | **Modifié** | 2026-12-19 | modifiée par D-104 (annuaire retiré) |
| D-055 | Politique de mot de passe par défaut : **12 caractères minimum**, sans règle de composition imposée, réglable dans Paramètres › Authentification. | Décidé | 2026-12-19 | — |
| D-056 | Journal d'audit **conservé sans limite** en v1, exportable en CSV. Une durée de rétention sera réglable plus tard. | Décidé | 2026-12-19 | — |
| D-057 | Import d'utilisateurs en **CSV UTF-8** (colonnes : nom, e-mail, poste, site, équipes, rôles), 1 000 lignes et 2 Mo maximum. Chaque ligne valide crée une invitation. | Décidé | 2026-12-19 | — |
| D-058 | Session web fermée après **120 minutes d'inactivité** par défaut, durée réglable. Les jetons mobiles n'expirent pas mais sont révocables. | Décidé | 2026-12-19 | — |
| D-059 | Limitation des tentatives : **5 essais par minute** par adresse e-mail et adresse IP, pour la connexion, la 2FA et le mot de passe oublié (limiteur natif de Laravel Rust). | Décidé | 2026-12-19 | — |
| D-070 | Accessibilité de l'accent : blanc sur `#FF1616` ne donne que 3,9:1, sous le seuil AA de 4,5. D'où **`accent-strong` `#D40F0F`** pour le fond des boutons, avec texte blanc (5,4:1), et **`accent-text`** pour le texte rouge (`#FF4D4D` en sombre, `#D40F0F` en clair). `#FF1616` reste la couleur de la marque (logo, indicateurs, focus). | Décidé | 2026-12-19 | précise D-037 |
| D-071 | Icônes **Lucide** (`lucide-vue-next`, `lucide-react-native`). | Décidé | 2026-12-19 | — |
| D-072 | Rédaction : **vouvoiement**, boutons à l'infinitif, aucun jargon technique dans l'interface. | Décidé | 2026-12-19 | — |
| D-073 | Administration web conçue **d'abord pour l'ordinateur** (barre latérale réduite sous 1280 px, en tiroir sous 1024 px). Authentification et compte entièrement adaptés à toutes les largeurs. | **Modifié** | 2026-12-19 | lié à D-054 ; modifiée par D-094 (barre toujours réduite) |
| D-074 | Succès : message flash éphémère (5 s). Erreur : message persistant dans la page. Chargement : squelettes au-delà de 300 ms seulement. | Décidé | 2026-12-19 | — |
| D-085 | **Quatrième statut d'utilisateur `désactivé`** (départ de l'organisation), distinct de la suspension (blocage temporaire) : motif obligatoire pris dans « Motifs de départ », sessions fermées et jetons révoqués, données et historique conservés, réactivation possible. L'action groupée de la liste est « Désactiver », jamais « Supprimer définitivement ». | Décidé | 2026-12-19 | précise D-052 |
| D-086 | Quatre référentiels du socle : **Postes, Sites, Motifs de suspension, Motifs de départ**. Même règle qu'avant : une valeur utilisée se désactive, son code se verrouille. | Décidé | 2026-12-19 | modifie D-038 |
| D-087 | **« Mon profil » = la fiche utilisateur appliquée à soi-même** (onglets Profil, Sessions, Activité ; mot de passe et 2FA dans le profil), comme dans la maquette. Le thème se choisit dans le menu de l'avatar, la langue FR/EN directement dans la barre du haut. Il n'y a plus d'écrans de compte séparés ; seules les fenêtres d'activation de la 2FA restent à dessiner. | Décidé | 2026-12-19 | lié à D-035, D-037 |
| D-088 | La barre du haut contient : recherche (palette de commandes), langue FR/EN, notifications, menu de l'avatar. **Aucun bouton de création global** (« Nouvelle tâche » retiré de la maquette). | Décidé | 2026-12-19 | lié à D-042 |
| D-089 | **Rôles système** marqués `roles.is_system`, ni supprimables ni renommables : *Administrateur* (`is_super`, tous les droits, non modifiable) et *Lecteur* (lecture seule, droits `*.view` modifiables). Les autres rôles sont libres. | Décidé | 2026-12-19 | précise D-021 |
| D-090 | Les 6 types de champs personnalisés : **Texte** (format facultatif, ex. `MZ-0000`), **Nombre** (unité, minimum, maximum, valeur par défaut), **Date** (avec ou sans heure), **Liste** (valeurs prises dans un référentiel), **Oui/Non**, **Fichier**. Option « afficher dans le tableau » par champ. | Décidé | 2026-12-19 | précise D-039 |
| D-091 | Le profil d'un utilisateur porte aussi un **responsable hiérarchique** (un autre utilisateur, facultatif) et un **fuseau horaire** (par défaut celui de l'organisation). | Décidé | 2026-12-19 | — |
| D-092 | Le **responsable d'une équipe ne peut pas en être retiré** tant qu'un autre membre n'a pas été désigné responsable (RG-24). | Décidé | 2026-12-19 | — |
| D-093 | Couleurs d'état du **thème clair** de la maquette sous le seuil AA pour un texte de 12 à 13 px : `success` `#0E8A4A` (4,42:1 sur blanc) et `warning` `#B26A00` (4,24:1). Proposition : `#0A7A40` (5,43:1 sur blanc, 4,80:1 sur `#F1F1F1`) et `#9E5E00` (5,18:1 et 4,59:1), dans la maquette et dans `theme.css`. | Décidé | 2026-12-20 | lié à D-070 ; appliquée à la maquette et à `theme.css` le 2026-12-20 |
| D-094 | **Barre latérale toujours réduite** à 72 px avec infobulles, comme la maquette, en tiroir sous 1024 px, sans forme dépliée. Son contenu suit D-096. | Décidé | 2026-12-19 | modifie D-073 |
| D-095 | **Trois fichiers de routes par module, ni plus ni moins** : `routes/site.rs` (pages visibles sans connexion : vitrine, connexion, mot de passe oublié, invitation), `routes/app.rs` (pages qui demandent une connexion, dont toute la zone `/admin`), `routes/api.rs` (`/api/v1`). Un fichier peut être vide mais existe toujours. Le provider les branche par une seule fonction de `core` ; à l'intérieur, des groupes nommés précisent le cas : `invites` (site.rs, un utilisateur connecté est renvoyé vers son espace), `admin` (app.rs, préfixe `/admin` + `admin.access`), `protege` (api.rs, jeton exigé). Un test d'architecture vérifie les trois fichiers. Reprend le branchement de modular-demo-vue (`site`, `app`, `api`). | Décidé | 2026-12-19 | précise D-027 |
| D-096 | **Contenu de la barre latérale** : Accueil (fixe, en haut), puis **5 places au plus** pour les modules les plus récents, puis l'icône ⋯ (`circle-ellipsis`, fixe, en bas) qui ouvre le menu « Autres modules » (M07) avec les modules plus anciens. Le calcul se fait par utilisateur après filtrage (droits FR-106, modules activés RG-20) ; ⋯ n'apparaît que s'il y a un débordement et s'allume quand la page ouverte y est rangée. Chaque module déclare son entrée (`navigation.rs` : libellé, icône, route, droit, date d'ajout, onglets) ; le serveur l'envoie dans la prop partagée `navigation`. Les sous-pages d'un module sont des onglets dans l'en-tête de page. | Décidé | 2026-12-19 | lié à D-042, D-094 ; précisée par D-100 |
| D-097 | **Trois zones** : **site** (public, sans connexion ; `/` est le site vitrine), **app** (connecté ; accueil `/app`, S09), **admin** (`/admin`, S10). Après connexion : `/admin` si l'utilisateur a `admin.access`, sinon `/app`. Un utilisateur connecté qui ouvre `/` voit la vitrine avec « Accéder à mon espace ». | Décidé | 2026-12-19 | modifie D-023 |
| D-098 | Le **module `blog`** (étape F) a servi à éprouver les modèles d'un module (policies, éditeur riche, images, événements) ; il ne fait pas partie du produit. Il est porté en Vue en LIV-1 comme module de référence (D-017), puis **retiré à la clôture de la v1** (T8-05) : code, migrations, droits, données de démonstration, pages. | Décidé | 2026-12-19 | lié à D-017 |
| D-099 | **Ordre personnel de la barre latérale** : chaque utilisateur réordonne par glisser-déposer les 5 places de la barre et les entrées du menu ⋯ ; glisser une entrée entre la barre et ⋯ la fait monter ou descendre (la 5ᵉ de la barre passe alors dans ⋯, la barre garde 5 places au plus). Accueil reste fixe. L'ordre est enregistré sur le compte (`users.nav_order`, liste ordonnée des clés de modules), donc commun à tous ses appareils, et tracé `user.preferences_updated`. Sans ordre personnel, D-096 s'applique (les plus récents) ; un nouveau module se place en tête des modules non classés ; un module sans droit est filtré et sa place revient au suivant. « Réinitialiser l'ordre » en bas de M07. Équivalent clavier et tactile : menu contextuel M08 (clic droit, appui long ou `Maj+F10`) avec Monter, Descendre, Déplacer vers Autres modules, Épingler dans la barre. Le mobile applique l'ordre sans le modifier en v1. | Remplacé | 2026-12-20 | remplacée par D-100 |
| D-100 | **Ordre de la barre latérale fixé par l'organisation** dans Paramètres › Modules (S74, droit `settings.update`) : la liste des modules se réordonne par glisser-déposer ou par les boutons ↑ ↓ ; les 5 premiers modules actifs forment la barre, les suivants passent sous ⋯, les modules désactivés sont en bas et non classés. Accueil reste fixe en tête. L'ordre est enregistré dans la clé `navigation.order` (liste de clés de modules) avec la barre d'enregistrement de Paramètres et tracé `setting.updated`. Chaque utilisateur voit cet ordre filtré par ses droits (la place d'un module masqué revient au suivant). Clé absente : D-096 s'applique (les plus récents) ; un module activé se place après le dernier module actif. Pas d'ordre personnel, pas de glisser dans la barre elle-même, pas de menu contextuel (M08 retiré). | Décidé | 2026-12-20 | remplace D-099, précise D-096 |
| D-101 | **Widgets de l'accueil** : chaque module déclare ses widgets (`widgets.rs` : clé, libellé, tailles 1, 2 ou 4 colonnes, droit, zones admin ou app, source de données). Une **disposition par zone** (accueil admin S10, accueil membre S09) se compose dans Paramètres › Accueil (S79, droit `settings.update`) sur une grille de 4 colonnes : ajouter depuis le catalogue, déplacer, changer la taille, retirer, revenir à la disposition par défaut. Clés `home.layout.admin` et `home.layout.app`, tracées `setting.updated`. À l'affichage, un widget n'apparaît que si son module est actif et que l'utilisateur a son droit ; les suivants comblent la place. Les données de chaque widget arrivent séparément (prop différée) pour qu'un widget lent ne bloque pas la page. L'utilisateur ne masque pas de widget pour lui-même en v1. | Décidé | 2026-12-20 | lié à D-046, D-100 |
| D-102 | **Garde-fous des widgets** : (1) les widgets sont écrits par les développeurs dans le code du module ; l'administrateur ne fait que les choisir, les placer et les dimensionner (aucun éditeur de widget, aucune requête saisie à l'écran). (2) `core` fournit **trois types génériques** : *Indicateur* (chiffre + évolution, 1 colonne), *Liste* (5 lignes au plus + « Voir tout », 2 colonnes), *Graphique en barres* (2 ou 4 colonnes) ; un module ne fournit qu'une fonction de données et sa déclaration, pas de composant. (3) **Catalogue v1 = les 8 widgets du tableau de bord actuel** (socle : utilisateurs, sécurité, audit) ; les widgets Stock, Tâches et RH de la maquette illustrent les modules métier futurs. Chaque widget n'accepte que les tailles qu'il déclare, sans réglage par widget (ni période, ni filtre) en v1. | Décidé | 2026-12-20 | précise D-101 |
| D-103 | **Widget « Mes raccourcis »** (type Liste, 2 colonnes, zones admin et membre, sans droit particulier) : les modules auxquels la personne a accès, dans l'ordre de la barre (D-100), 5 au plus, chacun avec son icône, son libellé et sa description, menant à la page du module ; « Voir tout » ouvre M07 s'il y en a plus. Il porte le catalogue v1 à 9 widgets et compose seul la disposition membre par défaut, pour que l'accueil S09 ne soit jamais vide. | Décidé | 2026-12-20 | précise D-102 |
| D-104 | **Mobile v1 = espace personnel** de l'utilisateur connecté (comptes internes) : connexion (mot de passe, SSO, 2FA), accueil personnel MS10 (notifications non lues, sécurité du compte), notifications, profil et préférences, écran 403. **Aucun élément de gestionnaire** : l'annuaire des utilisateurs et des équipes (FR-050, FR-053, FR-070) n'est plus sur le mobile, MS11 à MS13 sont retirés. Les modules métier pourront plus tard ajouter leurs écrans d'usage personnel comme onglets, déclarés côté serveur (D-105). | Décidé | 2026-12-23 | modifie D-054 |
| D-105 | **Aucun élément statique** (niveau 1) : le front web et le mobile ne contiennent aucune liste écrite dans leur code. Options des listes déroulantes et des filtres, barre latérale, menu de l'avatar, menus de ligne, onglets et barre d'onglets mobile sont fournis par le serveur (référentiels, registre des modules, `navigation`, droits de l'utilisateur) ; les libellés restent des clés de traduction (NFR-04). Certaines listes restent fixées par les développeurs côté serveur (statuts d'un compte, entrées du menu de l'avatar) : elles ne sont pas modifiables dans Paramètres. Un contrôle automatique (`bun run statiques`) refuse une liste en dur dans un composant (NFR-11, CA-30). | Décidé | 2026-12-23 | — |
| D-106 | **Connexion mobile par numéro de téléphone** : chaque compte peut porter un numéro de téléphone (`users.phone`, format international E.164, unique s'il est renseigné, RG-26). Le numéro est **facultatif à la saisie** (invitation, import, profil web) mais **obligatoire pour l'API de connexion mobile** : l'app se connecte avec numéro + mot de passe ; un compte sans numéro reçoit la même réponse qu'un mauvais mot de passe. L'indicatif par défaut vient de Paramètres › Général (`general.phone_country`, D-105). Le web continue de se connecter par e-mail. Pas de code par SMS en v1 (D-043 inchangée) : sur le mobile, « mot de passe oublié » demande le numéro et envoie le lien à l'e-mail du compte ; le numéro n'est pas vérifié par SMS en v1 et ne se modifie que sur le web. | Décidé | 2026-12-24 | — |
| D-108 | Couleur `danger` du **thème clair** : `#D91A1A` sur son fond `danger-soft` posé sur une carte blanche donne **4,49:1**, sous le seuil AA de 4,5 (badge « Suspendu », relevé par le test des contrastes de T1-02). Proposition : **`#D61919`** (4,60:1 sur son fond, 4,63:1 sur `#F1F1F1`, teinte quasi identique), dans la maquette et dans `theme.css`. | Décidé | 2026-12-24 | lié à D-070, D-093 ; appliquée à la maquette et à `theme.css` le 2026-12-24 |
| D-109 | **Module utilisateurs d'abord, écran par écran** : après T1-08, le module utilisateurs est construit en entier avant le reste des phases 2 à 4, en quatre lots vérifiés l'un après l'autre : **U1** tables `users`/`roles` (05 §2 : statut, langue, fuseau, thème, téléphone, dernière connexion, e-mail unique sans casse, `is_system`, `scope`) et liste S20 complète (indicateurs, filtres rôle et statut, badges de statut, dernière connexion) ; **U2** fiche S21 (Profil, Rôles, Sessions, Activité), suspension, désactivation et réactivation ; **U3** invitations S25/S27, import CSV, actions groupées ; **U4** onglet Équipes (équipes, membres, responsable). Les dépendances (référentiels, `audit_logs`, `teams`, queue) sont construites **au minimum, dans le lot qui en a besoin**, selon 05, plutôt qu'en phase 2 complète. Chaque lot se clôt par « vérifie Ux ». | Décidé | 2026-12-25 | modifie l'ordre de 06 (T2-01, T2-03, T2-04, T4-01 à T4-04 avancés par morceaux) ; lié à D-080 |
| D-110 | **Prénom et nom séparés** : `users.first_name` et `users.last_name`, obligatoires dans les formulaires (création S22, profil S21). `users.name` reste le **nom complet**, recalculé à chaque enregistrement (`User::full_name`), pour les listes, la recherche, le tri et les messages. | Décidé | 2026-12-25 | modifie 05 §2 (`users`) ; lié à D-080 |
| D-111 | **Grille des permissions effectives** (S28) : chaque capability déclare dans son module une ressource (ligne), une colonne parmi Voir, Créer, Modifier, Supprimer, Exporter, Approuver, et un groupe (`CapabilitySpec`, clés i18n). Une capability qui n'entre dans aucune colonne (suspendre, agir en tant que) est listée sous sa ressource en « Autres droits ». Une case sans capability affiche « — » (aucune suppression de compte, D-052). La portée affichée est la plus large accordée par les rôles ; un super-administrateur a tout, portée « Tout ». La grille est en lecture seule. | Décidé | 2026-12-25 | lié à D-076, D-052 ; `core::authz::CapabilitySpec` |
| D-112 | **U3 découpé en deux lots** : U3a = invitations (S25, S27, S05, E23, révocation), e-mails mis en file, réinitialisation du mot de passe (M23 : lien et mot de passe temporaire), changement obligatoire S07, « Prévenir par email » (M21) ; U3b = import CSV (S26, E22) et actions groupées (M29). Chaque lot est clos par son « vérifie ». | Décidé | 2026-12-25 | précise D-109 |
| D-113 | **Inviter ou créer depuis S25** : la fenêtre « Inviter des utilisateurs » propose « Envoyer une invitation par email » (par défaut, lien valable 7 jours) ou « Créer les comptes maintenant » (compte actif tout de suite, mot de passe temporaire affiché une seule fois en E24). Le formulaire « Nouvel utilisateur » de U1, qui faisait inventer le mot de passe d'un autre, est retiré. Le prénom et le nom, inconnus quand on n'a saisi que l'e-mail, sont demandés (pré-remplis s'ils sont connus) à l'acceptation S05 et au changement S07. Toute évolution d'écran est maquettée avant le code (rappel du porteur, D-042, D-083). | Décidé | 2026-12-25 | modifie 03 (S25, S05) ; lié à D-110, D-114 |
| D-114 | **Mot de passe temporaire** : généré par le serveur (M23 « Générer un mot de passe temporaire », ou création directe D-113), montré une seule fois (E24, avec Copier), jamais envoyé par e-mail ni journalisé. Le compte porte `must_change_password` : à la connexion suivante, toute page de la zone app ou admin renvoie vers S07 (nouveau mot de passe, confirmation, prénom et nom) tant qu'il n'est pas changé. L'ancien mot de passe cesse de fonctionner dès la génération ; les sessions sont fermées si l'option est cochée. | Décidé | 2026-12-25 | ajoute S07, E24 à 03 ; modifie 05 §2 (`users`) |
| D-115 | **E-mails en local** : un Mailpit propre au projet dans `docker-compose.yml`, SMTP sur le port 1026 et boîte de réception sur http://localhost:8026 (les ports 1025 et 8025 sont pris par le Mailpit de MZ_AGREMENT). Les e-mails partent par la file (`queue:work`, déjà lancé par `bun run dev`). *Note U3a :* Laravel Rust 0.2 n'a pas de transport SMTP ; l'envoi passe par l'API HTTP de Mailpit (`MAIL_MAILER=mailpit`, `MAILPIT_URL=http://127.0.0.1:8026`, transport `bootstrap/mail.rs`). Le lien de réinitialisation S04 vaut 60 minutes (durée fixée par le framework) et connecte la personne après le changement. | Décidé | 2026-12-25 | lié à D-067 |
| D-116 | **Fidélité totale à la maquette, écran par écran** : tout ce que montre la maquette est affiché, même sans back-end (cases à cocher, indicateurs, listes déroulantes, onglets, entrées de la barre, recherche globale, cloche, actions groupées). Le clic sur un élément sans écran affiche un toast « Disponible dans un prochain lot » (`useSoon`, `NavTab.soon`). Les valeurs qui n'existent pas encore en base (équipes avant U4, double authentification) reprennent les textes de la maquette et sont regroupées dans un seul fichier par module (`users/mockup.rs`), à retirer quand la donnée existera. Un élément impossible à respecter est signalé au porteur. Assouplit D-042 (le bouton garde sa destination maquettée, mais s'affiche avant qu'elle existe) et D-105 pour ces seules valeurs. Première vue : S20 Utilisateurs · Liste. | Décidé | 2026-12-25 | assouplit D-042, D-105 |
| D-117 | **2FA exigée par rôle, en plus du réglage global** : chaque rôle porte une case « Exige la double authentification » (éditeur de rôle S41). La 2FA est obligatoire pour un utilisateur si le réglage `auth.two_factor_required` l'impose (RG-17) **ou** si l'un de ses rôles l'exige. Un tel utilisateur passe par S06 à sa prochaine connexion et ne peut plus désactiver sa 2FA (M62 grisé). Colonne `roles.requires_two_factor` (booléen, false). | Décidé | 2026-12-25 | précise RG-17, D-034 |
| D-118 | **Choix de la méthode de 2FA affiché, application seule active** : S06 et M61 montrent un sélecteur « Méthode » avec Application d'authentification (par défaut), E-mail et SMS. E-mail et SMS affichent le toast « Bientôt » (D-116) et ne s'activent pas : la v1 reste en TOTP (D-034, D-053), les SMS attendent un vrai fournisseur (D-043, D-106). | Décidé | 2026-12-26 | précise D-034 |
| D-119 | **Export PDF du journal d'audit prévu, CSV seul en v1** : M50 montre les formats CSV et PDF ; PDF affiche le toast « Bientôt » jusqu'à son lot. L'export CSV reprend les filtres de S50, période comprise, et s'inscrit lui-même au journal. | Décidé | 2026-12-26 | précise FR-092 |
| D-120 | **Demandes d'accès avancées, sans notification avant LIV-7** : T5-03 (E05, M06, E06, S43, M45) est construite avec LIV-3/LIV-5 dans le module `rbac`, sous Rôles. M06 est une fenêtre avec un message facultatif. S43 et M45 montrent le droit en libellé (« Journal d'audit · Voir ») avec son code en petit. Aucune notification (ni cloche ni e-mail) avant T7-02 : les phrases « vous êtes notifié » sont retirées jusque-là. Le message de M45 est gardé dans `access_requests.response_message`. | Décidé | 2026-12-26 | avance T5-03, précise D-045 |
| D-121 | **Droits des demandes d'accès et portées** : accorder une demande (M45) revient à attribuer un rôle, donc exige `rbac.manage` **et** `rbac.assign` (le même droit que « Ajouter un rôle » sur une fiche) ; refuser exige `rbac.manage`. Sans `rbac.assign`, « Accorder le rôle » est grisé avec une infobulle. L'envoi d'une demande (M06) est limité à 5 par minute et par compte (comme D-059). Pas de règle « pas sa propre demande » : le super administrateur n'en fait jamais et un détenteur de `rbac.assign` peut déjà s'attribuer un rôle par sa fiche. Les portées « Équipe » et « Ses propres » de la grille sont enregistrées mais appliquées par le serveur seulement avec les équipes (LIV-4) ; d'ici là un droit vaut pour tous les comptes. | Décidé | 2026-12-26 | précise D-045, D-120 |
| D-122 | **Icônes des équipes via Iconify (bibliothèque Lucide seule)** : le sélecteur d'icône de M30/M31 devient une recherche. **Notre serveur** interroge l'API publique Iconify (`api.iconify.design/search`, `prefix=lucide`, 48 résultats au plus) : seul le mot cherché part, jamais l'adresse ni une donnée de l'utilisateur. À l'enregistrement, le serveur récupère le SVG de l'icône choisie, le **nettoie** (éléments de dessin seulement, ni script ni attribut `on*`) et le **stocke en base** (`teams.icon` = nom `lucide:…`, `teams.icon_svg`) : l'affichage ne dépend jamais d'Iconify. Sans réponse d'Iconify, le champ affiche « Recherche indisponible » et les icônes déjà choisies restent affichées. Avant toute saisie, le sélecteur montre des suggestions envoyées par le serveur (D-105). Recherche en anglais en v1 (mots-clés Lucide), traduction plus tard. Une seule bibliothèque pour garder l'unité visuelle du design system. | Décidé | 2026-12-26 | modifie la liste fermée `teams::icons::CHOICES` de T4a |
| D-123 | **Droits hérités d'une équipe et 404 hors portée** : (1) ajouter un membre à une équipe qui a un rôle par défaut, ou choisir ou changer ce rôle par défaut, exige **en plus** `rbac.assign` (sinon `teams.manage_members` ou `teams.update` suffirait à donner les droits d'un rôle sans pouvoir attribuer de rôle) ; retirer un membre n'exige que `teams.manage_members`. (2) Les droits effectifs d'un compte = ses rôles personnels + les rôles par défaut de ses équipes actives (RG-07) ; pour un même droit, la **portée la plus large** l'emporte ; un rôle hérité ne donne jamais les pouvoirs du super administrateur. Calculés **une fois par requête**. (3) Une ressource qui existe mais sort de la portée de l'utilisateur renvoie **404**, comme si elle n'existait pas (T2-06) ; un droit absent renvoie 403 (CA-22). | Décidé | 2026-12-26 | précise RG-07 et CA-14 |
| D-121 | **Réinitialisation de la 2FA par un administrateur** : un administrateur ne peut pas activer la 2FA d'un autre (le secret TOTP est sur le téléphone de la personne, D-034), mais il peut la **réinitialiser** (téléphone perdu) : lien dans la carte Sécurité de la fiche (M64, avec « Déconnecter ses sessions actives » coché par défaut) et case « Réinitialiser aussi la double authentification » de M23. Droit `users.reset_two_factor`, portée **Tous uniquement** (avec le mot de passe, il permettrait de prendre un compte). Interdit sur soi-même (Mon profil) et sur un super admin, sauf par un super admin. Inscrit au journal d'audit. « Exiger la 2FA pour ce compte » n'est pas retenu pour l'instant. | Décidé | 2026-12-26 | précise D-034, D-117 |

---

## 5. Reporté

| Sujet | Motif | Rouvrir quand |
|---|---|---|
| Multi-tenant (plusieurs organisations) | D-030 | un deuxième client réel |
| Routes typées façon Wayfinder | volontairement hors étape G | après le portage Vue |
| Paramétrage multilingue des contenus | D-035 | besoin exprimé |
| Fournisseurs réels SMS, Teams et Slack | D-043 | après la v1 |

## 6. Dettes et vérifications en attente

Elles sont notées ici pour ne pas rester cachées dans un statut (leçon AGREMENTS).

| Sujet | État | Action |
|---|---|---|
| Étape G2 (`bootstrap/`, tests par module) | **soldée** : vérifiée le 2026-12-19 avec LIV-0 | — |
| Pages React existantes (core, auth, users, blog) | contraires à D-013 | portage selon D-017 |
| Messages de validation en français littéral | **soldée** le 2026-12-24 (T1-03) : le serveur n'envoie plus que des clés, valeurs comprises (`users.user.created?name=…`) | — |
| Badge `danger` du thème clair à 4,49:1 | **soldée** le 2026-12-24 (D-108, `#D61919`) | — |
| Le blog journalise dans les logs, pas dans l'audit | contraire à RG-18 | soldée par son retrait (D-098, T8-05) ; d'ici là, harnais CA-20 étendu au blog |

## 7. Questions au porteur

Toutes les questions de la v0.1 ont reçu leur réponse le 2026-12-19 : « Oui pour tout, Expo ». D-004 à D-006, D-015, D-017, D-018, D-026, D-036, D-043, D-044 et D-047 à D-053 sont passées à *Décidé*.

Questions ouvertes par 01 (PRD) : réponse le 2026-12-19, « Oui pour tout ». D-054 à D-059 sont passées à *Décidé*.

Questions ouvertes par 02 (TRD) : réponse le 2026-12-19, « Oui pour tout ». D-060 à D-069 sont passées à *Décidé*.

Questions ouvertes par 04 (UX/UI) : réponse le 2026-12-19, « Oui pour tout ». D-070 à D-074 sont passées à *Décidé*.

Questions ouvertes par 05 (schéma) : réponse le 2026-12-19, « Oui pour tout ». D-075 à D-080 sont passées à *Décidé*.

Questions ouvertes par 06 (plan) : réponse le 2026-12-19, « Vas-y ». D-081 à D-083 sont passées à *Décidé*.

Question ouverte par 09 (backlog) : réponse le 2026-12-19, « Oui pour tout ». D-084 est passée à *Décidé*.

Écarts entre la maquette et la documentation (relevés le 2026-12-19) : réponse le 2026-12-19, « Oui pour tout, corrige aussi la maquette ». D-085 à D-092 sont *Décidé*, et la maquette a été corrigée : boutons principaux en `accent-strong`, textes au vouvoiement (D-072), « Nouvelle tâche » retiré, action groupée « Désactiver ».

Navigation, routes et zones : réponse le 2026-12-19, « Oui pour tout, vas-y ». D-094 à D-098 sont *Décidé*.

Ordre de la barre latérale par glisser-déposer : réponse le 2026-12-20, « Oui je valide alors ». D-099 était *Décidé*.

Ordre de la barre dans Paramètres › Modules et widgets de l'accueil : réponse le 2026-12-20, « Oui pour tout, vas-y ». D-100 remplace D-099 (ordre de l'organisation, pas d'ordre personnel), D-101 est *Décidé* (une disposition par zone, pas de masquage personnel en v1).

Couleurs d'état du thème clair : réponse le 2026-12-20, « Oui pour D-093 ». D-093 est *Décidé* : `success` `#0A7A40`, `warning` `#9E5E00` (variables de la maquette et `packages/tokens/theme.css`).

Garde-fous des widgets : réponse le 2026-12-20, « Oui pour les trois garde-fous ». D-102 est *Décidé*.

Accueil membre : réponse le 2026-12-20, « Oui, ajoute le widget Mes raccourcis et dessine l'accueil membre ». D-103 est *Décidé*, S09 maquetté.

Périmètre du mobile et éléments statiques : réponse le 2026-12-23, « Cas A, niveau 1, oui lance le lot L5 ». D-104 (mobile = espace personnel, comptes internes) et D-105 (aucune liste en dur, niveau 1 : listes fournies par le serveur, pas toutes modifiables par l'administrateur) sont *Décidé*.

Connexion mobile par téléphone : réponse le 2026-12-24, « Mot de passe, téléphone obligatoire, SMS plus tard, vas-y », précisée par « une colonne facultative lors du remplissage mais obligatoire pour l'API de connexion mobile ». D-106 est *Décidé*.

Composants de base : consigne du 2026-12-24, « ne mets pas les composants communs dans le module core mais crée un dossier dans packages ». D-107 est *Décidé*.

Couleur `danger` du thème clair : réponse le 2026-12-24, « oui ». D-108 est *Décidé* : `#D61919` (variable de la maquette et `packages/tokens/theme.css`).

Ordre du module utilisateurs : réponses le 2026-12-25, « U1→U4 par écran » et « construire les dépendances au besoin ». D-109 est *Décidé*.

Fiche utilisateur (U2) : réponses le 2026-12-25, « Séparer (Recommandé) » pour le prénom et le nom, « Grille de la maquette » pour les permissions. D-110 et D-111 sont *Décidés*.

Lot U3 : réponses le 2026-12-25, « Deux lots (Recommandé) », « Remplacer par Inviter » avec la possibilité d'inviter ou de créer depuis l'application, maquette d'abord, « Mailpit propre au projet », et les deux méthodes de réinitialisation avec une maquette dédiée. D-112 à D-115 sont *Décidés*.

Lot e-mails, audit et demandes d'accès : réponses le 2026-12-26, « le select les montre avec un toast Bientôt », PDF « on le fera mais pour l'instant toast Bientôt », « Code rbac, sous Rôles », « Maintenant, cloche plus tard », « Dessiner la fenêtre M06 », « Rien avant LIV-7 », « Libellé + code discret ». D-118 à D-120 sont *Décidés*.

Droits des demandes d'accès : vérification des actions sensibles le 2026-12-26, réponse « Oui j'approuve les cas proposé ». D-121 est *Décidé*.

Aucune question ouverte.
