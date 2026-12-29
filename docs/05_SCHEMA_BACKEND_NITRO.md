# 05 — Schéma back-end · Nitro

| Champ | Valeur |
|---|---|
| Version | 0.6 |
| Date | 2026-12-19 |
| Statut | **Validé** par le porteur le 2026-12-19 · v0.3 : alignement sur la maquette (D-085 à D-092) · v0.4 : `users.nav_order` (D-099) · v0.5 : `users.nav_order` retirée, clés `navigation.order` et `home.layout.*` (D-100, D-101) · v0.6 : `users.phone` et `general.phone_country` (D-106) · v0.7 : `users.first_name`, `users.last_name` (D-110) |
| Dépend de | 00 (MCD, RG, cycles de vie), 01 (FR, SEC), 02 (modules, dépendances), 03 (écrans, droits cités), 07 |
| Vérifié contre | les migrations existantes (`auth`, `core`, `blog`), `users/enums/capability.rs`, `blog/enums/capability.rs`, la doc `schema.md` (jsonb, `check`, `alter` + `change()`) |
| Préséance | Le registre 07 fait foi (D-001). **Ce document définit la liste fermée des droits (§4), des codes d'audit (§5) et des erreurs (§6)** : tout code utilisé dans le code ou dans un autre document doit y figurer. |

---

## 1. Conventions

| Sujet | Règle |
|---|---|
| Noms | tables au pluriel en `snake_case` ; tables de liaison `a_b` dans l'ordre alphabétique (`role_user`, `team_user`) |
| Clés | `id` bigint auto-incrémenté (`table.id()`) ; clés étrangères `<entité>_id` avec contrainte |
| Dates | `timestamp` (UTC) ; `created_at` / `updated_at` via `timestamps()` sauf mention |
| Énumérations | **texte + contrainte `CHECK`** nommée `<table>_<colonne>_check` (pas de type `enum` PostgreSQL), plus simple à faire évoluer (D-077) |
| JSON | `jsonb` |
| Secrets | `*_encrypted` (texte chiffré par l'*encrypter* d'application, SEC-05) ; `*_hash` (SHA-256 en hexadécimal, 64 caractères, SEC-06) |
| Suppression | pas de suppression logique (`deleted_at`) ; on utilise des statuts (`active`, `status`) quand les RG l'exigent |
| Rangement | chaque table appartient à **un** module, qui porte sa migration (D-027). Une clé étrangère ne pointe que vers une table d'un module que le propriétaire a le droit d'importer (02 §4.2) |
| Évolution | tant qu'aucune donnée réelle n'existe, on **modifie les migrations existantes** et on recrée la base (`migrate:fresh --seed`) ; après la première mise en service, uniquement des migrations d'ajout (D-080) |

### 1.1 Placement qui découle des dépendances

`auth` n'importe que `core` (D-020). Ses tables ne peuvent donc pas pointer vers `teams` ni vers `settings`. D'où ce placement (D-075) :

| Donnée | Module | Raison |
|---|---|---|
| Statut du compte (`users.status`) | `auth` | lu à chaque connexion (RG-03) |
| Poste, site (`user_profiles`) | `users` | pointent vers `reference_values` (`settings`) |
| Invitations | `users` | proposent des équipes (`teams`) ; l'écran d'acceptation S05 est servi par `users`, qui appelle `auth` pour créer le compte |
| Historique des suspensions et des désactivations | `users` | motif = `reference_values` |
| Responsable hiérarchique (`user_profiles.manager_id`) | `users` | information de profil, sans effet sur les droits |

---

## 2. Tables existantes et leurs évolutions

| Table (module) | Existe | Changements |
|---|---|---|
| `users` (auth) | id, name, email (unique), email_verified_at, password, remember_token, timestamps | + `first_name`, `last_name` texte (D-110 ; `name` reste le nom complet, recalculé) · + `status` texte `CHECK IN ('invited','active','suspended','deactivated')` défaut `'active'` (D-085) · + `locale` `CHECK IN ('fr','en')` nullable (null = langue de l'organisation) · + `timezone` texte nullable, nom IANA (null = fuseau de l'organisation, D-091) · + `theme` `CHECK IN ('dark','light')` nullable · + `phone` texte nullable, E.164, index unique partiel `WHERE phone IS NOT NULL` (RG-26, D-106) · + `last_login_at` · `password` devient nullable (compte SSO seul, compte invité) · e-mail unique **sans casse** : index unique sur `lower(email)` (RG-02) |
| `sessions` (auth) | id, user_id, ip_address, user_agent, payload, last_activity | aucun |
| `roles` (auth) | id, name (unique), label, is_super | + `description` texte nullable · + `is_system` booléen défaut false (D-089 : ni supprimable ni renommable) · + `timestamps()` · + `requires_two_factor` booléen défaut false (D-117) · `CHECK (NOT is_super OR is_system)` : seul le rôle système Administrateur est super |
| `role_user` (auth) | role_id, user_id, unique | + `assigned_by` (→ users, nullable, `null_on_delete`) · + `created_at` |
| `role_capability` (auth) | id, role_id, capability (100), unique(role_id, capability) | + `scope` texte `CHECK IN ('own','team','all')` défaut `'all'` (D-032) |
| `api_tokens` (auth) | id, user_id, name, token_hash (unique), last_used_at, timestamps | + `device` texte nullable (affiché dans S23 et S62) |
| `cache`, `jobs`, `failed_jobs`, `job_batches` (core) | créés par `queue::tables!` | aucun |
| `authors`, `categories`, `tags`, `posts`, `post_tag` (blog) | étape F | aucun (le blog écrira dans l'audit, 07 §6) |

## 3. Nouvelles tables

### 3.1 `auth`

**`user_identities`** — comptes SSO liés (D-033)
| Colonne | Type | Contraintes |
|---|---|---|
| id | bigint | PK |
| user_id | → users | `cascade_on_delete` |
| provider | texte | `CHECK IN ('google','microsoft')` |
| provider_user_id | texte | unique(provider, provider_user_id) |
| created_at | timestamp | |

**`two_factor_secrets`** — 2FA TOTP (D-034, D-053)
| Colonne | Type | Contraintes |
|---|---|---|
| id | bigint | PK (le framework impose une clé `id`) |
| user_id | → users | unique, `cascade_on_delete` |
| secret_encrypted | texte | |
| confirmed_at | timestamp | nullable (null = activation commencée mais pas confirmée) |
| last_used_step | bigint | nullable : dernier pas TOTP accepté, un code ne sert qu'une fois |

**`two_factor_recovery_codes`**
| Colonne | Type | Contraintes |
|---|---|---|
| id | bigint | PK |
| user_id | → users | `cascade_on_delete` |
| code_hash | char(64) | |
| used_at | timestamp | nullable (CA-06 : un code utilisé ne repasse pas) |

**`password_reset_tokens`** — lien à usage unique, 60 min (SEC-09)
| Colonne | Type | Contraintes |
|---|---|---|
| email | texte | PK |
| token_hash | char(64) | |
| created_at | timestamp | |

**`mobile_auth_codes`** — échange SSO mobile (D-066)
| Colonne | Type | Contraintes |
|---|---|---|
| code_hash | char(64) | PK |
| user_id | → users | `cascade_on_delete` |
| expires_at | timestamp | création + 60 s |
| used_at | timestamp | nullable |

Règle : la 2FA est active pour un utilisateur si et seulement si `two_factor_secrets.confirmed_at` est renseigné. Le filtre « Sans 2FA » (E20) en découle ; il n'y a pas de colonne en double dans `users`. La 2FA est **obligatoire** pour un utilisateur si `auth.two_factor_required` l'impose ou si l'un de ses rôles a `requires_two_factor` (D-117) ; la confiance « 30 jours » est un cookie chiffré lié au secret (changer de secret la révoque), sans table.

### 3.2 `users`

**`user_profiles`**
| Colonne | Type | Contraintes |
|---|---|---|
| user_id | → users | PK, `cascade_on_delete` |
| job_title_id | → reference_values | nullable, `no_action_on_delete` (RG-12) |
| site_id | → reference_values | nullable, `no_action_on_delete` |
| manager_id | → users | nullable, `null_on_delete` ; `CHECK (manager_id <> user_id)` (RG-25) |

L'identifiant interne affiché sur la fiche (`USR-0042`) n'est pas stocké : c'est `users.id` mis en forme.

**`invitations`** (RG-02, RG-15)
| Colonne | Type | Contraintes |
|---|---|---|
| id | bigint | PK |
| email | texte | index sur `lower(email)` |
| name | texte | nullable |
| token_hash | char(64) | unique |
| status | texte | `CHECK IN ('pending','accepted','expired','revoked')` |
| invited_by | → users | nullable, `null_on_delete` |
| user_id | → users | nullable : compte créé à l'acceptation |
| expires_at | timestamp | |
| accepted_at, revoked_at | timestamp | nullable |
| timestamps | | |

Index unique **partiel** `invitations(lower(email)) WHERE status = 'pending'` : une seule invitation en attente par adresse (RG-02). Il est créé par une requête brute dans la migration si le constructeur ne propose pas les index partiels.

**`invitation_role`** (invitation_id → invitations `cascade`, role_id → roles `cascade`, unique) · **`invitation_team`** (invitation_id → invitations `cascade`, team_id → teams `cascade`, unique)

> **Tel que construit en U3a (2026-12-25).** Le compte `invited` est créé dès l'invitation (§7, D-113), comme le dit le tableau des transitions : `invitations.user_id` est donc **obligatoire** (→ users `cascade`, indexé) et la colonne `name` n'existe pas (le prénom et le nom sont sur le compte, devinés de l'adresse puis corrigés en S05). Les rôles choisis sont posés directement sur le compte : pas de table `invitation_role`. `invitation_team` arrivera avec les équipes (U4). Côté `users` : `password` est **nullable** tant que l'invitation n'est pas acceptée, et `must_change_password` (booléen, faux par défaut) envoie vers S07 après un mot de passe temporaire (D-114).

**`suspensions`** (RG-14)
| Colonne | Type | Contraintes |
|---|---|---|
| id | bigint | PK |
| user_id | → users | `cascade_on_delete`, index |
| reason_id | → reference_values | `no_action_on_delete` |
| comment | texte | nullable |
| starts_at | timestamp | |
| ends_at | timestamp | nullable ; `CHECK (ends_at IS NULL OR ends_at > starts_at)` |
| suspended_by | → users | nullable, `null_on_delete` |
| lifted_at | timestamp | nullable (réactivation) |
| lifted_by | → users | nullable, `null_on_delete` |

Une suspension est **en cours** si `lifted_at IS NULL AND (ends_at IS NULL OR ends_at > now())`. `users.status = 'suspended'` est tenu à jour par l'action et par la tâche planifiée `LiftExpiredSuspensions` (toutes les heures, 02 §5.3). La tâche ne touche qu'aux comptes encore au statut `suspended` : elle ne réactive jamais un compte désactivé.

**`deactivations`** (RG-14, D-085)
| Colonne | Type | Contraintes |
|---|---|---|
| id | bigint | PK |
| user_id | → users | `cascade_on_delete`, index |
| reason_id | → reference_values (liste `departure_reasons`) | `no_action_on_delete` |
| comment | texte | nullable |
| deactivated_at | timestamp | |
| deactivated_by | → users | nullable, `null_on_delete` |
| reactivated_at | timestamp | nullable |
| reactivated_by | → users | nullable, `null_on_delete` |

Désactiver un compte suspendu clôt sa suspension en cours (`lifted_at`) dans la même transaction. L'action groupée « Désactiver » applique un même motif à toute la sélection, exclut le compte de l'auteur et écrit un audit par compte.

### 3.3 `teams`

**`teams`**
| Colonne | Type | Contraintes |
|---|---|---|
| id | bigint | PK |
| name | texte | index unique sur `lower(name)` (la confirmation par saisie du nom, D-041, suppose un nom unique) |
| description | texte | nullable |
| icon | texte(50) | nullable ; nom d'une icône Lucide (`lucide:shopping-cart`), cherchée sur Iconify par le serveur (D-122) ; `lucide:users` à défaut |
| icon_svg | texte | nullable ; dessin de `icon`, nettoyé (`teams::svg`) et copié à l'enregistrement : l'affichage ne dépend jamais d'Iconify (D-122) |
| default_role_id | → roles | nullable, `no_action_on_delete` (RG-10 : un rôle par défaut ne se supprime pas). Jamais un rôle super administrateur (`teams.team.super_role`, T4a) : l'héritage donnerait tous les droits à chaque membre |
| active | booléen | défaut true |
| timestamps | | |

**`team_user`**
| Colonne | Type | Contraintes |
|---|---|---|
| id | bigint | PK (T4a : le modèle du framework en exige une) |
| team_id | → teams | `cascade_on_delete` (RG-11 : la suppression retire les héritages) |
| user_id | → users | `cascade_on_delete`, index |
| is_lead | booléen | défaut false (responsable, FR-072). Retirer ce membre, ou lui ôter `is_lead`, est refusé tant qu'aucun autre membre n'est responsable (RG-24, ERR-042) |
| timestamps | | `created_at` = date d'arrivée dans l'équipe (T4a : `updated_at` ajouté avec) |
| | | unique(team_id, user_id) |

Le responsable est toujours membre (`teams.team.lead_not_member`). L'audit des équipes enregistre `name`, `default_role`, `lead`, `member(s)` dans `before`/`after` (T4a).

### 3.4 `rbac`

Les rôles restent dans `auth` (D-021). `rbac` ne possède que :

**`access_requests`** (D-045)
| Colonne | Type | Contraintes |
|---|---|---|
| id | bigint | PK |
| user_id | → users | `cascade_on_delete` |
| capability | texte (100) | droit manquant, nullable |
| path | texte | écran demandé |
| screen | texte (200) | nom de l'écran en clés jointes par `|` (S43 « depuis … »), nullable (D-120) |
| message | texte | nullable |
| status | texte | `CHECK IN ('sent','granted','refused')` |
| handled_by | → users | nullable, `null_on_delete` |
| granted_role_id | → roles | nullable, `null_on_delete` |
| response_message | texte | réponse de M45, visible dans « Traitées », nullable (D-120) |
| handled_at | timestamp | nullable |
| timestamps | | |

`CHECK (status = 'sent' OR handled_at IS NOT NULL)`.

### 3.5 `audit`

**`audit_logs`** (RG-18, D-061)
| Colonne | Type | Contraintes |
|---|---|---|
| id | bigint | PK |
| occurred_at | timestamp | défaut `now()`, index |
| code | texte (60) | code du §5, index |
| actor_type | texte | `CHECK IN ('user','system','api_key')` |
| actor_id | bigint | nullable (null pour `system`) ; pas de clé étrangère, pour que le journal survive à tout |
| impersonator_id | bigint | nullable (SEC-13) |
| target_type | texte | nullable (`user`, `team`, `role`, `setting`, `reference_value`, `api_key`…) |
| target_id | bigint | nullable |
| before | jsonb | nullable, secrets masqués |
| after | jsonb | nullable, secrets masqués |
| ip_address | texte (45) | nullable |
| user_agent | texte | nullable |

Index : `(target_type, target_id, occurred_at)` pour l'onglet Activité (S24) ; `(actor_id, occurred_at)`. Pas de colonne `updated_at`. L'application n'a aucune route de modification ni de suppression. Avec un utilisateur de base distinct en production, on pourra retirer `UPDATE` et `DELETE` sur la table.

### 3.6 `settings`

**`settings`** — paramètres de l'organisation (D-078)
| Colonne | Type | Contraintes |
|---|---|---|
| key | texte (100) | PK, ex. `general.name`, `auth.two_factor_required` |
| value | jsonb | |
| updated_by | → users | nullable, `null_on_delete` |
| updated_at | timestamp | |

La liste des clés, leur type et leur valeur par défaut sont déclarés dans le code (`settings/enums/setting_key.rs`). Une clé absente prend sa valeur par défaut. Clés v1 :

| Clé | Type | Défaut | FR |
|---|---|---|---|
| `general.name` | texte | « Nitro » | FR-020 |
| `general.logo_path` | texte ou null | null | FR-020 |
| `general.timezone` | texte | `Africa/Abidjan` (à confirmer) | FR-020, valeur par défaut de `users.timezone` |
| `general.date_format` | texte | `dd/MM/yyyy` | FR-020 |
| `general.default_locale` | `fr` / `en` | `fr` | FR-020, RG-21 |
| `general.phone_country` | code pays ISO 3166 | `CI` (+225) | RG-26, D-106 |
| `appearance.default_theme` | `dark` / `light` | `dark` | FR-021 |
| `auth.password_min_length` | entier ≥ 8 | 12 | D-055 |
| `auth.two_factor_required` | booléen | false | RG-17 |
| `auth.sso_google_enabled`, `auth.sso_microsoft_enabled` | booléen | false | FR-004 |
| `auth.invitation_ttl_days` | entier 1 à 30 | 7 | D-050 |
| `auth.session_idle_minutes` | entier 15 à 1440 | 120 | D-058 |
| `modules.<code>.enabled` | booléen | true | RG-20 |
| `navigation.order` | liste de clés de modules ou null | null (= les plus récents, D-096) | FR-109, D-100 |
| `home.layout.admin`, `home.layout.app` | liste de `{widget, taille}` ou null | null (= disposition par défaut déclarée par le code) | FR-110, D-101 |

**`reference_lists`**
| Colonne | Type | Contraintes |
|---|---|---|
| code | texte (50) | PK (`job_titles`, `sites`, `suspension_reasons`, `departure_reasons`, D-086) |
| system | booléen | true pour les listes du socle (non supprimables) |

Le libellé et « Utilisé par » viennent du code (clés de traduction), pas de la base.

**`reference_values`**
| Colonne | Type | Contraintes |
|---|---|---|
| id | bigint | PK |
| list_code | → reference_lists(code) | `cascade_on_delete` |
| code | texte (50) | unique(list_code, code) ; verrouillé si utilisé (RG-12, contrôlé par l'action) |
| label_fr, label_en | texte | (D-035 : interface FR/EN, donc les valeurs affichées le sont aussi) |
| position | entier | ordre (réordonnable) |
| active | booléen | défaut true |
| timestamps | | |

« Utilisé » se calcule par une requête sur les tables qui pointent vers la valeur (`user_profiles`, `suspensions`, `deactivations`) et sur les valeurs des champs personnalisés de type Liste. Grâce à `no_action_on_delete`, la base elle-même refuse de supprimer une valeur utilisée (RG-12).

**`custom_fields`** (D-039)
| Colonne | Type | Contraintes |
|---|---|---|
| id | bigint | PK |
| entity | texte | `CHECK IN ('user','team')` |
| code | texte (50) | unique(entity, code) |
| label_fr, label_en | texte | |
| type | texte | `CHECK IN ('text','number','date','select','boolean','file')` : Texte, Nombre, Date, Liste, Oui/Non, Fichier (D-090) |
| options | jsonb | nullable ; selon le type : `text` `{format}` (ex. `MZ-0000`) · `number` `{unit, min, max, default}` · `date` `{with_time}` · `file` `{max_size_mb}` |
| list_code | → reference_lists(code) | nullable, `no_action_on_delete` ; `CHECK ((type = 'select') = (list_code IS NOT NULL))` : une Liste prend ses valeurs dans un référentiel |
| required | booléen | |
| show_in_table | booléen | défaut false : colonne proposée dans le tableau des utilisateurs ou des équipes |
| position | entier | |
| active | booléen | |
| timestamps | | |

**`custom_field_role`** (custom_field_id → custom_fields `cascade`, role_id → roles `cascade`, unique). Aucune ligne pour un champ = visible par tous ceux qui voient l'entité.

**`custom_field_values`**
| Colonne | Type | Contraintes |
|---|---|---|
| custom_field_id | → custom_fields | `no_action_on_delete` (RG-13) |
| entity_id | bigint | id de l'utilisateur ou de l'équipe |
| value | jsonb | validée selon `type` et `options` par l'action ; Liste = id de la valeur de référentiel ; Fichier = `{path, name, size, mime}` |
| updated_at | timestamp | |
| | | PK(custom_field_id, entity_id) |

`entity_id` n'a pas de clé étrangère, puisqu'il dépend de `entity`. Les actions de suppression d'équipe nettoient ces valeurs dans la même transaction (D-079).

### 3.7 `integrations`

**`integrations`**
| Colonne | Type | Contraintes |
|---|---|---|
| channel | texte | PK, `CHECK IN ('smtp','sms','teams','slack')` |
| config_encrypted | texte | JSON chiffré |
| status | texte | `CHECK IN ('configured','ok','error')` |
| last_tested_at | timestamp | nullable |
| last_error_key | texte | nullable (clé de traduction) |
| updated_at | timestamp | |

« Non configurée » = pas de ligne.

**`channel_outbox`** — messages des canaux simulés (D-043)
| Colonne | Type | Contraintes |
|---|---|---|
| id | bigint | PK |
| channel | texte | `CHECK IN ('sms','teams','slack')` |
| recipient | texte | |
| body | texte | |
| created_at | timestamp | |

**`api_keys`** (RG-16)
| Colonne | Type | Contraintes |
|---|---|---|
| id | bigint | PK |
| name | texte | |
| prefix | char(11) | `nk_` + 8 caractères, unique |
| key_hash | char(64) | unique |
| created_by | → users | nullable, `null_on_delete` |
| last_used_at | timestamp | nullable |
| revoked_at | timestamp | nullable ; aucune action ne remet null |
| created_at | timestamp | |

**`api_key_capability`** (api_key_id → api_keys `cascade`, capability texte (100), unique). Portée toujours `all` (02 §5.7).

**`webhooks`**
| Colonne | Type | Contraintes |
|---|---|---|
| id | bigint | PK |
| url | texte | `CHECK (url LIKE 'https://%')` hors local, contrôlé par le validateur |
| events | jsonb | liste de codes du §5 |
| secret_encrypted | texte | |
| active | booléen | |
| created_by | → users | nullable, `null_on_delete` |
| timestamps | | |

**`webhook_deliveries`**
| Colonne | Type | Contraintes |
|---|---|---|
| id | bigint | PK |
| webhook_id | → webhooks | `cascade_on_delete`, index |
| event | texte (60) | |
| attempt | entier | 1 à 5 (D-067) |
| response_status | entier | nullable |
| error_key | texte | nullable |
| created_at | timestamp | |

### 3.8 `notifications`

**`notifications`**
| Colonne | Type | Contraintes |
|---|---|---|
| id | bigint | PK |
| user_id | → users | `cascade_on_delete` |
| type | texte (60) | code d'événement |
| data | jsonb | paramètres de la clé de traduction, lien |
| read_at | timestamp | nullable |
| created_at | timestamp | |

Index `(user_id, read_at, created_at)`.

**`notification_rules`** (FR-023)
| Colonne | Type | Contraintes |
|---|---|---|
| event | texte (60) | PK, code de notification (§5.2) |
| channels | jsonb | sous-ensemble de `["app","mail","sms","teams","slack"]` |
| recipients | jsonb | `{"capabilities": [...], "subject": bool}` : détenteurs d'un droit, et/ou la personne concernée |
| updated_at | timestamp | |

---

## 4. Liste fermée des droits

Les droits sont déclarés dans `enums/capabilities.rs` de chaque module (RG-04). « Portées » = portées admises dans l'éditeur (S41). Renommages par rapport au code actuel (D-076) : `users.create` → `users.invite` ; `users.delete` supprimé (D-052) ; `roles.manage` → `rbac.manage`.

| Droit | Portées | Permet | Écrans |
|---|---|---|---|
| `users.view` | own, team, all | voir la liste et les fiches | S20 à S23 |
| `users.invite` | all | inviter, renvoyer, révoquer | S25, S27 |
| `users.import` | all | importer un CSV | S26 |
| `users.update` | own, team, all | modifier un profil, déconnecter les sessions | M28, M26 |
| `users.suspend` | team, all | suspendre, désactiver (seul ou en groupe) et réactiver | M21, M22, M29 |
| `users.reset_password` | team, all | envoyer un lien de réinitialisation | M23 |
| `users.reset_two_factor` | all | réinitialiser la double authentification d'un utilisateur (D-121) | M23, M64 |
| `users.impersonate` | all | naviguer en tant que | M91 |
| `teams.view` | own, team, all | voir les équipes (`own` et `team` = ses équipes) | S30, S31 |
| `teams.create` | all | créer | M30 |
| `teams.update` | team, all | modifier, choisir le rôle par défaut | M31 |
| `teams.manage_members` | team, all | ajouter et retirer des membres | M27, M32, M33 |
| `teams.delete` | all | supprimer | M34 |
| `rbac.view` | all | voir les rôles, comparer | S40, S42 |
| `rbac.manage` | all | créer, modifier, dupliquer, supprimer un rôle ; traiter les demandes d'accès | S41, S43, M40 à M45 |
| `rbac.assign` | team, all | attribuer et retirer un rôle direct | M24, M25 |
| `audit.view` | all | consulter le journal et l'onglet Activité | S24, S50, S51 |
| `audit.export` | all | exporter en CSV | M50 |
| `settings.update` | all | Général, Apparence, Authentification, Notifications, Modules, Branding | S70 à S74, S78 |
| `settings.references` | all | listes de référence et valeurs | S75, S76, M75, M76 |
| `settings.custom_fields` | all | champs personnalisés | M77, M78 |
| `integrations.manage` | all | canaux de communication et tests | S77, M80 à M83, M89 |
| `integrations.api_keys` | all | clés API | M84 à M86 |
| `integrations.webhooks` | all | webhooks | M87, M88 |
| `blog.write`, `blog.publish`, `blog.delete`, `blog.taxonomy` | own, all (`write`, `delete`) ; all (autres) | inchangés (étape F) | blog |

Les actions sur **son propre** compte (S60 à S63, MS30, MS31 : profil, mot de passe, 2FA, sessions, préférences) ne demandent aucun droit : elles exigent seulement d'être connecté. Chaque garde-fou (RG-08, RG-09) est vérifié dans l'action, quel que soit le droit.

**Rôles système** (D-089), créés par la migration et non par un seeder de démonstration : `admin` « Administrateur » (`is_super`, `is_system`, non modifiable) et `viewer` « Lecteur » (`is_system`, droits `*.view` en portée `all` à l'installation, modifiables). Les 7 autres rôles de la maquette (Manager, Comptable, Développeur, Commercial, Support, RH, Magasinier) sont des données de démonstration. La maquette affiche « 36 permissions » : le catalogue v1 en compte moins (ci-dessus) ; le chiffre affiché est calculé, jamais écrit en dur.

## 5. Listes fermées des codes

### 5.1 Codes d'audit

Format `<objet>.<événement>`. Chaque module les déclare dans `enums/audit_codes.rs` ; le test CA-20 vérifie qu'aucune mutation n'écrit un code hors de cette liste.

La liste ci-dessous est celle que le code émet (`modules::audit_codes()`, mise à jour le 29/12 avec J4b). Les codes *en italique* sont prévus pour des écrans pas encore construits : ils entrent dans `enums/audit_codes.rs` avec leur écran.

| Module | Codes |
|---|---|
| auth | `auth.login`, `auth.login_failed`, `auth.logout`, `auth.token_revoked`, `auth.recovery_code_used`, `user.password_changed`, `user.password_reset_requested`, `user.password_reset`, `user.two_factor_enabled`, `user.two_factor_disabled`, `user.recovery_codes_regenerated` ; *`auth.sso_linked`, `auth.token_created`, `user.preferences_updated`* |
| users | `user.created`, `user.invited`, `user.imported`, `user.updated`, `user.avatar_updated`, `user.avatar_removed`, `user.suspended`, `user.reactivated`, `user.suspension_lifted`, `user.deactivated`, `user.impersonation_started`, `user.impersonation_stopped`, `user.password_reset_sent`, `user.two_factor_reset`, `user.sessions_revoked`, `auth.session_revoked`, `invitation.resent`, `invitation.revoked`, `invitation.accepted`, `invitation.expired`, `role.assigned`, `role.unassigned` |
| teams | `team.created`, `team.updated`, `team.default_role_changed`, `team.lead_changed`, `team.member_added`, `team.member_removed`, `team.deleted` |
| rbac | `role.created`, `role.duplicated`, `role.updated`, `role.deleted`, `access_request.sent`, `access_request.granted`, `access_request.refused` |
| settings | *`setting.updated`, `reference_value.created`, `reference_value.updated`, `reference_value.reordered`, `reference_value.activated`, `reference_value.deactivated`, `reference_value.deleted`, `custom_field.created`, `custom_field.updated`, `custom_field.activated`, `custom_field.deactivated`, `custom_field.deleted`, `module.enabled`, `module.disabled`* |
| integrations | *`integration.configured`, `integration.tested`, `api_key.created`, `api_key.revoked`, `webhook.created`, `webhook.updated`, `webhook.deleted`, `webhook.delivery_failed`* |
| audit | `audit.exported` |
| blog | `post.created`, `post.updated`, `post.published`, `post.deleted`, `taxonomy.updated` |

Notes :
- Le module qui **écrit** un code le déclare, même si son préfixe désigne un autre objet. Par exemple `role.assigned`/`role.unassigned` (fiche utilisateur, actions groupées) et `auth.session_revoked` (fermer une session depuis la fiche ou « Mon profil ») sont dans `users`. Les codes sur le compte lui-même (`user.password_*`, `user.two_factor_*`) sont dans `auth`.
- Changements de nom par rapport à la première version de cette liste : `auth.password_changed` → `user.password_changed`, `auth.password_reset_requested` → `user.password_reset_requested`, `auth.password_reset` → `user.password_reset`, `auth.two_factor_enabled|disabled` → `user.two_factor_enabled|disabled`, `auth.recovery_codes_regenerated` → `user.recovery_codes_regenerated`, `user.impersonation_ended` → `user.impersonation_stopped`. `user.profile_updated_self` n'existe pas : « Mon profil » écrit `user.updated`, comme la fiche ; l'acteur est alors le compte lui-même.
- Ajoutés : `user.created` (création directe ou mot de passe temporaire, S25), `user.avatar_updated`, `user.avatar_removed` (photo, U3d), `user.two_factor_reset` (D-121).
- `auth.login`, `auth.login_failed` et `auth.recovery_code_used` sont des lectures, pas des mutations. On les trace quand même pour la sécurité. Ils ne sont donc pas comptés par CA-20 : la règle « exactement une entrée par mutation » s'applique aux mutations.
- `user.imported` est écrit **une fois par import**, avec dans `after` le nombre de lignes créées et rejetées. Chaque invitation créée écrit aussi `user.invited`. CA-20 attend donc 1 + *n* entrées pour cette route.
- Accorder une demande d'accès écrit `access_request.granted` et le `role.assigned` qui en découle : CA-20 attend 2 entrées pour cette route. Ce sont les deux seules exceptions, déclarées dans `tests/audit/ca20.rs`.
- Retirer une photo absente ne change rien et n'écrit rien.
- `invitation.expired` et `user.suspension_lifted` ont pour acteur `system`.

### 5.2 Événements notifiables et webhooks

Un sous-ensemble des codes d'audit, utilisable dans `notification_rules.event` et `webhooks.events` :
`user.invited`, `invitation.accepted`, `user.suspended`, `user.deactivated`, `user.reactivated`, `team.member_added`, `team.member_removed`, `role.assigned`, `role.unassigned`, `access_request.sent`, `access_request.granted`, `access_request.refused`, `webhook.delivery_failed`, `integration.tested`, `post.published`.

## 6. Catalogue des erreurs

Le serveur renvoie la **clé**, que le client traduit (D-036). Le **code** ERR sert au support et aux tests. Format API : 02 §5.9.

| Code | Clé | HTTP | Cas | Règle |
|---|---|---|---|---|
| ERR-001 | `auth.login.failed` | 422 | e-mail (web) ou numéro (mobile) ou mot de passe incorrect, compte sans numéro sur le mobile (message unique) | SEC-09, D-106 |
| ERR-002 | `auth.login.locked`, `rbac.access.throttled` | 429 | trop de tentatives | D-059 |
| ERR-003 | `auth.login.suspended` | 403 | compte suspendu | RG-03 |
| ERR-004 | `auth.login.not_activated` | 403 | compte encore au statut invité | RG-03 |
| ERR-005 | `auth.two_factor.invalid_code`, `auth.two_factor.invalid_recovery` | 422 | code TOTP ou code de secours faux ou déjà utilisé | CA-06 |
| ERR-006 | `auth.two_factor.required_by_org`, `auth.two_factor.required_by_role` | 403 | 2FA obligatoire non activée | RG-17 |
| ERR-007 | `auth.sso_no_account` | 403 | SSO sans compte ni invitation | SEC-10 |
| ERR-008 | `auth.sso_disabled` | 403 | fournisseur désactivé | FR-004 |
| ERR-009 | `auth.reset.invalid` | 422 | lien de réinitialisation expiré ou déjà utilisé | SEC-09 |
| ERR-010 | `auth.mobile_code_invalid` | 422 | code d'échange mobile expiré ou utilisé | D-066 |
| ERR-011 | `core.error.unauthenticated` | 401 | session ou jeton absent ou révoqué | — |
| ERR-012 | `auth.password.too_short` | 422 | mot de passe trop court | D-055 |
| ERR-013 | `auth.login.deactivated` | 403 | compte désactivé | RG-03 |
| ERR-020 | `core.error.forbidden`, `rbac.role.cannot_manage`, `teams.team.assign_required` | 403 | droit ou portée insuffisants | RG-19 |
| ERR-021 | `users.roles.last_super_admin` | 409 | l'action supprimerait le dernier super-administrateur actif | RG-08 |
| ERR-022 | `users.roles.cannot_remove_own_admin`, `users.two_factor_reset.cannot_self` | 409 | se suspendre, se désactiver ou retirer ses propres droits d'administration | RG-09 |
| ERR-023 | `users.impersonation.forbidden`, `users.impersonation.cannot_self`, `users.impersonation.cannot_super_admin`, `users.impersonation.already_active` | 403 | cible avec rôle super, ou impersonation déjà en cours | SEC-13 |
| ERR-030 | `users.invite.email_taken`, `users.user.email_taken` | 422 | e-mail déjà utilisé | RG-02 |
| ERR-031 | `users.invite.pending` | 422 | invitation déjà en attente pour cette adresse | RG-02 |
| ERR-032 | `users.invitation.closed` | 410 | invitation expirée, révoquée ou acceptée | RG-15 |
| ERR-033 | `users.suspension_reason_required` | 422 | motif absent ou inactif | RG-14 |
| ERR-034 | `users.import.too_large`, `users.import.too_heavy` | 422 | plus de 1 000 lignes ou plus de 2 Mo | D-057 |
| ERR-035 | `users.import.bad_format` | 422 | fichier non CSV UTF-8 ou colonnes manquantes | D-057 |
| ERR-036 | `users.inherited_role` | 409 | tentative de retirer un rôle hérité | RG-07 |
| ERR-037 | `users.departure_reason_required` | 422 | désactivation sans motif ou avec un motif inactif | RG-14 |
| ERR-038 | `users.profile.manager_self` | 422 | responsable hiérarchique = l'utilisateur lui-même, ou compte inexistant | RG-25 |
| ERR-039 | `users.profile.phone_taken` | 422 | numéro de téléphone déjà utilisé par un autre compte | RG-26 |
| ERR-040 | `teams.team.name_taken` | 422 | nom d'équipe déjà pris | §3.3 |
| ERR-041 | `teams.team.confirmation_mismatch` | 422 | nom saisi incorrect pour la suppression | RG-11 |
| ERR-042 | `teams.team.lead_required` | 422 (T4a : erreur de validation, affichée sur le formulaire ou sous la liste des membres) | retirer le responsable, ou lui ôter ce rôle, sans en avoir désigné un autre | RG-24 |
| ERR-050 | `rbac.role.still_assigned` | 409 | rôle attribué ou rôle par défaut d'une équipe | RG-10 |
| ERR-051 | `rbac.role.unknown_capability`, `rbac.access.unknown_capability` | 422 | droit non déclaré dans le code | RG-04 |
| ERR-052 | `rbac.role.scope_refused` | 422 | portée non admise pour ce droit | §4 |
| ERR-053 | `rbac.role.super_locked` | 409 | modification des droits d'un rôle super (inutile, il a tout) | RG-05 |
| ERR-054 | `rbac.role.system_locked`, `rbac.role.system_name_locked` | 409 | supprimer ou renommer un rôle système | RG-10, D-089 |
| ERR-060 | `settings.value_in_use` | 409 | supprimer une valeur ou un champ déjà utilisé, ou modifier son code | RG-12, RG-13 |
| ERR-061 | `settings.core_module_locked` | 409 | désactivation d'un module du socle | RG-20 |
| ERR-062 | `settings.invalid_value` | 422 | valeur hors bornes pour une clé de paramètre | §3.6 |
| ERR-063 | `settings.custom_field_invalid` | 422 | options incohérentes pour le type (minimum > maximum, Liste sans référentiel, format invalide) | D-090 |
| ERR-070 | `integrations.test_failed` | 502 | échec du test d'un canal (détail dans `last_error_key`) | FR-040 à FR-042 |
| ERR-071 | `integrations.not_configured` | 409 | envoi sur un canal non configuré | D-043 |
| ERR-072 | `integrations.api_key_revoked` | 401 | clé API révoquée | RG-16 |
| ERR-080 | `access.request_duplicate` | 409 | demande identique déjà en attente | D-045 |
| ERR-090 | `core.error.not_found` | 404 | ressource absente ou hors portée (on ne révèle pas son existence) | SEC-04 |
| ERR-091 | `core.error.validation` | 422 | erreur de validation générique (détail dans `fields`) | — |
| ERR-099 | `core.error.server` | 500 | erreur inattendue | — |

Les clés suivent la règle des trois segments (`<module>.<objet>.<élément>`, D-036) et sont celles que le code émet ; la correspondance vit dans `core/errors.rs` (`CATALOGUE`). Une ligne qui garde une clé à deux segments (`auth.sso_disabled`…) décrit une erreur pas encore construite : sa clé définitive est fixée avec sa fonctionnalité.

Hors portée = 404 plutôt que 403 pour une ressource précise (fiche d'un utilisateur hors de mes équipes), pour ne pas révéler qu'elle existe. Le 403 reste la réponse pour un écran entier sans droit (E05, demande d'accès possible).

## 7. Transitions d'état autorisées

Chaque transition est faite par une action qui écrit le code d'audit indiqué. Aucune autre transition n'est possible (leçon AGREMENTS : toutes les transitions sont déclarées ici, sans exception).

| Objet | De → À | Action | Audit |
|---|---|---|---|
| `users.status` | — → `invited` | création à l'invitation ou à l'import | `user.invited` |
| | `invited` → `active` | acceptation | `invitation.accepted` |
| | `active` → `suspended` | suspension | `user.suspended` |
| | `suspended` → `active` | réactivation manuelle | `user.reactivated` |
| | `suspended` → `active` | fin de suspension (tâche planifiée) | `user.suspension_lifted` |
| | `active` → `deactivated` | désactivation (seule ou groupée) | `user.deactivated` |
| | `suspended` → `deactivated` | désactivation ; la suspension en cours est close | `user.deactivated` |
| | `deactivated` → `active` | réactivation manuelle | `user.reactivated` |
| `invitations.status` | — → `pending` | invitation, renvoi | `user.invited`, `invitation.resent` |
| | `pending` → `accepted` | acceptation | `invitation.accepted` |
| | `pending` → `expired` | tâche planifiée | `invitation.expired` |
| | `pending` → `revoked` | révocation ; ou renvoi (l'ancienne est révoquée, une nouvelle est créée) | `invitation.revoked` |
| `access_requests.status` | — → `sent` | demande | `access_request.sent` |
| | `sent` → `granted` / `refused` | traitement | `access_request.granted` / `.refused` |
| `api_keys.revoked_at` | null → date | révocation | `api_key.revoked` |
| `integrations.status` | — → `configured` → `ok` / `error` | enregistrement, test | `integration.configured`, `integration.tested` |
| `reference_values.active`, `custom_fields.active`, `teams.active` | true ⇄ false | activer / désactiver | `*.activated`, `*.deactivated` |

Un compte `invited` qui n'a plus d'invitation `pending` reste `invited` : un nouvel envoi lui en crée une. On ne supprime pas de compte (D-052).

## 8. Données de démonstration (seeders)

Elles sont rangées dans le module propriétaire de chaque table (D-027) :

| Module | Données |
|---|---|
| auth | rôles système `admin` et `viewer` (migration) ; compte administrateur local ; comptes de démo existants (redacteur@, editeur@) conservés |
| settings | listes `job_titles` (16 valeurs de la maquette), `sites` (4), `suspension_reasons` (5), `departure_reasons` (4, dont « Fin de contrat ») ; champs personnalisés Utilisateur (Matricule : Texte au format `MZ-0000` ; Date d'embauche : Date ; Contact d'urgence : Texte) et Équipe (Centre de coût, inactif) |
| teams | Finance (9 membres, rôle par défaut Comptable), Achats |
| rbac (via auth) | les 7 rôles non système de la maquette : Manager, Comptable, Développeur, Commercial, Support, RH, Magasinier |
| users | Kofi Diallo (Manager + Comptable), Mariam Traoré (cas 403), utilisateurs sans 2FA, un compte suspendu, un compte désactivé, des invitations en attente, des responsables hiérarchiques |

Les noms et valeurs exacts seront **relevés dans la maquette** (03 §9.3, 04 §12).

## 9. Index et performance (NFR-01, NFR-02)

| Besoin | Index |
|---|---|
| Liste des utilisateurs, recherche | `users(lower(email))` unique ; `users(status)` ; recherche sur le nom par `ILIKE` (un index `pg_trgm` sera ajouté si NFR-01 n'est pas tenu) |
| Portée `team` | `team_user(user_id)` et la clé unique `(team_id, user_id)` : sous-requête `user_id IN (SELECT user_id FROM team_user WHERE team_id IN (mes équipes))` |
| Droits effectifs | `role_user(user_id)` ; `role_capability(role_id)` ; `teams(default_role_id)`. Calcul en **deux requêtes** au plus par requête HTTP (02 §5.1) |
| Activité d'un utilisateur | `audit_logs(target_type, target_id, occurred_at)` et `(actor_id, occurred_at)` |
| Notifications non lues | `notifications(user_id, read_at, created_at)` |

## 10. Traçabilité RG → schéma

| RG | Mise en œuvre |
|---|---|
| RG-02 | index unique `lower(users.email)` ; index unique partiel sur les invitations en attente |
| RG-03 | `users.status` + `CHECK` ; suppression des sessions et jetons dans les actions de suspension et de désactivation |
| RG-04 | `role_capability.capability` contrôlé contre le catalogue (ERR-051) |
| RG-05, RG-06 | §9, calcul des droits effectifs |
| RG-07 | héritage calculé à partir de `team_user` et `teams.default_role_id`, jamais stocké ; ERR-036 |
| RG-08, RG-09 | contrôle dans les actions, ERR-021 et ERR-022 |
| RG-10 | `teams.default_role_id` `no_action_on_delete` ; contrôle `role_user` dans l'action (ERR-050) ; `roles.is_system` (ERR-054) |
| RG-11 | `team_user` `cascade_on_delete` ; nettoyage de `custom_field_values` |
| RG-12, RG-13 | `no_action_on_delete` vers `reference_values` et `custom_fields` ; ERR-060 |
| RG-14 | `suspensions.reason_id` et `deactivations.reason_id` non nuls ; ERR-033, ERR-037 |
| RG-15 | `invitations.expires_at`, tâche `ExpireInvitations` |
| RG-16 | `api_keys.key_hash`, `revoked_at` à sens unique |
| RG-17 | `two_factor_secrets.confirmed_at` ; ERR-006 |
| RG-18 | `audit_logs`, §5.1, D-061 |
| RG-20 | clés `modules.<code>.enabled` ; ERR-061 |
| RG-21 | `users.locale`, `users.theme` nullables + clés `general.default_locale`, `appearance.default_theme` |
| RG-23 | colonnes `*_encrypted` et `*_hash` |
| RG-24 | `team_user.is_lead`, contrôle dans les actions de retrait et de changement de responsable (ERR-042) |
| RG-26 | index unique partiel sur `users.phone` ; normalisation E.164 avec `general.phone_country` (ERR-039) |
| RG-25 | `CHECK (manager_id <> user_id)` ; `users.timezone` nullable + clé `general.timezone` (ERR-038) |

## 11. Décisions introduites par ce document

D-075 à D-080, validées le 2026-12-19 :

| Id | Objet |
|---|---|
| D-075 | Invitations, profils (poste, site) et suspensions dans le module `users`, pas dans `auth` (§1.1) |
| D-076 | Renommage des droits existants : `users.create` → `users.invite`, `users.delete` supprimé, `roles.manage` → `rbac.manage` ; liste fermée du §4 |
| D-077 | Énumérations en texte + `CHECK`, pas de type `enum` PostgreSQL |
| D-078 | Paramètres en clé/valeur `jsonb`, clés typées et valeurs par défaut déclarées dans le code |
| D-079 | Valeurs des champs personnalisés dans une table unique `(champ, entité)` sans clé étrangère vers l'entité, nettoyées par les actions |
| D-080 | Tant qu'aucune donnée réelle n'existe : on modifie les migrations existantes et on recrée la base ; ensuite, uniquement des migrations d'ajout |

La v0.3 applique D-085 (statut `deactivated`, table `deactivations`), D-086 (liste `departure_reasons`), D-089 (`roles.is_system`), D-090 (types de champs, `list_code`, `show_in_table`), D-091 (`manager_id`, `users.timezone`) et D-092 (ERR-042).
