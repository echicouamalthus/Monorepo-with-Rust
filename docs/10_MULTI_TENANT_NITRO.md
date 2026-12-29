# Nitro multi-tenant : éléments et schéma

| | |
|---|---|
| Statut | **Proposition**, à valider par le porteur (remplacerait D-030) |
| Date | 2026-12-29 |
| Source | document de travail « Nitro multi-tenant : éléments et schéma » |

> Les organisations, les personnes et le domaine cités en exemple (MZ Groupe id 1, Acme Côte d'Ivoire id 2, Awa Koné, Paul Yao, `nitro.mzgroupe.ci`) sont fictifs. Ils servent d'occurrences.

## 1. Point de départ

Nitro ne connaît aujourd'hui qu'une seule organisation par instance (D-030, RG-01). Pour en héberger plusieurs, il faut remplacer cette décision. Il faut aussi ajouter une colonne `organization_id` partout, et poser trois verrous d'isolation avant d'aller plus loin avec les paramètres (T2-05).

| Élément | État au 29/12/2026 | Ce qu'il faut |
| --- | --- | --- |
| Décision | D-030 : une seule organisation, multi-tenant reporté | Une nouvelle décision, D-124 |
| Tables métier | aucune colonne d'organisation (hypothèse du PRD) | `organization_id` sur chaque table d'organisation |
| Table `settings` | codée en J2 le 29/12 (non encore vérifiée), PK = `key` | PK = `(organization_id, key)`, et un niveau plateforme au-dessus |
| Écrans Paramètres S70 à S78 | maquettés, routes vides (`settings/routes/app.rs`) | à coder en tenant compte de l'organisation |
| Portées (`Scope::All / Team / Own`) | cloisonnent à l'intérieur d'une organisation | une frontière au-dessus : l'organisation |
| Zones (D-097) | site, `/admin`, `/app` | une zone `/platform` réservée aux opérateurs |
| Impersonation (U5) | à l'intérieur de l'instance | base pour « Entrer dans l'organisation » |
| Base de données | PostgreSQL | permet la sécurité au niveau des lignes (RLS) |

Le meilleur moment est maintenant. LIV-2 (droits, audit, queue, paramètres) est en cours. La table `settings` (J2) est récente : la passer à `(organization_id, key)` maintenant coûte une migration. Plus tard, il faudrait reprendre aussi l'audit et toutes les requêtes.

## 2. Vocabulaire

Quatre mots suffisent. Une personne a une seule identité, et elle peut appartenir à plusieurs organisations avec un rôle différent dans chacune.

| Terme | Définition | Occurrence |
| --- | --- | --- |
| Plateforme | L'instance Nitro que nous exploitons. Elle fixe les valeurs par défaut et les limites. | `nitro.mzgroupe.ci` |
| Organisation (tenant) | Un client de la plateforme. Ses données ne sont jamais visibles d'une autre organisation. | « MZ Groupe » (id 1), « Acme Côte d'Ivoire » (id 2) |
| Appartenance | Le lien entre une identité et une organisation, avec son statut et ses rôles. | Awa Koné est Administratrice chez MZ Groupe et Membre chez Acme. |
| Opérateur | Une personne de notre équipe. Elle agit au niveau plateforme, hors du RBAC des organisations. | un membre de notre équipe, rôle `platform.owner` |
| Organisation courante | L'organisation de la requête en cours, déduite du sous-domaine ou du sélecteur. | `acme.nitro.mzgroupe.ci` donne l'organisation 2. |

Deux règles en découlent. Un rôle, une équipe, un référentiel ou un paramètre appartient toujours à une seule organisation. Un opérateur ne voit les données d'une organisation qu'en y entrant explicitement, et c'est tracé.

## 3. Schéma de données

Le schéma ajoute des tables de plateforme. Il pose `organization_id` sur toutes les tables d'organisation, et laisse l'identité (`users`, 2FA) commune.

```mermaid
erDiagram
    plans ||--o{ organizations : "offre"
    platform_operators |o--|| users : "est un"
    organizations ||--o{ organization_user : "1 → n"
    users ||--o{ organization_user : "appartient à"
    organizations ||--o{ roles : "organization_id"
    organizations ||--o{ teams : "organization_id"
    organizations ||--o{ settings : "organization_id"
    organizations ||--o{ reference_lists : "organization_id"
    organizations ||--o{ custom_fields : "organization_id"
    organizations ||--o{ invitations : "organization_id"
    organizations ||--o{ api_keys : "organization_id"
    organizations |o--o{ audit_logs : "null = plateforme"
    organization_user ||--o{ team_user : "FK composite"
    teams ||--o{ team_user : "FK composite"
    organization_user ||--o{ role_user : "FK composite"
    roles ||--o{ role_user : "FK composite"
```

Une organisation a une offre (`plans`). Une identité la rejoint par `organization_user`. Toutes les tables d'organisation sont filtrées par la RLS sur `organization_id`.

### 3.1 Tables de plateforme (sans `organization_id`)

| Table | Colonnes clés | Rôle |
| --- | --- | --- |
| `organizations` | id, slug (unique), name, status (`active`, `suspended`, `archived`), plan_code, created_by, timestamps | Un client |
| `plans` | code (PK), label_fr, label_en, limits jsonb, modules jsonb | L'offre : modules autorisés et quotas |
| `platform_settings` | key (PK), value jsonb, updated_by | Les valeurs par défaut de la plateforme |
| `platform_operators` | user_id (PK), role (`owner`, `support`), created_at | Nous |
| `organization_user` | organization_id, user_id, status, joined_at ; PK (organization_id, user_id) | Les appartenances |

### 3.2 Tables d'identité (communes)

`users` garde l'e-mail unique sans casse (RG-02), le mot de passe, la 2FA, la langue, le thème et le fuseau. Le **statut** (`invited`, `active`, `suspended`, `deactivated`) passe dans `organization_user`. Ainsi, être suspendu chez Acme n'empêche pas de se connecter chez MZ Groupe.

### 3.3 Tables d'organisation (avec `organization_id`)

| Table | Changement | Clé ou unicité |
| --- | --- | --- |
| `roles`, `role_user`, `permission_role` | + organization_id | unique(organization_id, code) |
| `teams`, `team_user` | + organization_id | unique(organization_id, slug) |
| `invitations`, `access_requests` | + organization_id | e-mail unique par organisation |
| `settings` | + organization_id | PK (organization_id, key) |
| `reference_lists`, `reference_values` | + organization_id | unique(organization_id, list_code, code) |
| `custom_fields`, `custom_field_values` | + organization_id | unique(organization_id, entity, code) |
| `user_profiles`, `suspensions`, `deactivations` | + organization_id | un profil par appartenance |
| `api_keys`, `webhooks` | + organization_id | une clé ne sert que son organisation |
| `audit_logs` | + organization_id (null = événement de plateforme) | index (organization_id, occurred_at) |
| `jobs` (payload) | organization_id dans la charge utile | la tâche rétablit le contexte |

### 3.4 Occurrences

**`organizations`**

| id | slug | name | status | plan_code |
| --- | --- | --- | --- | --- |
| 1 | mzgroupe | MZ Groupe | active | entreprise |
| 2 | acme-ci | Acme Côte d'Ivoire | active | standard |
| 3 | demo | Démo commerciale | suspended | essai |

**`organization_user`** : une identité, deux appartenances

| organization_id | user_id | status | rôles (via `role_user`) |
| --- | --- | --- | --- |
| 1 | 42 (Awa Koné) | active | Administrateur |
| 2 | 42 (Awa Koné) | suspended | Membre |
| 2 | 57 (Paul Yao) | active | Administrateur |

**`roles`** : le même code, deux lignes distinctes

| id | organization_id | code | system |
| --- | --- | --- | --- |
| 10 | 1 | admin | true |
| 11 | 2 | admin | true |
| 12 | 2 | comptable | false |

**`settings`**

| organization_id | key | value |
| --- | --- | --- |
| 1 | general.name | "MZ Groupe" |
| 1 | auth.two_factor_required | true |
| 2 | general.name | "Acme Côte d'Ivoire" |
| 2 | modules.blog.enabled | false |

À la création, les rôles système et les listes système (Postes, Sites, Motifs de suspension, Motifs de départ) sont copiés dans la nouvelle organisation. Chacune peut ensuite les modifier sans toucher aux autres.

## 4. Isolation stricte

L'isolation repose sur trois verrous, chacun suffisant seul pour bloquer une fuite courante. Le code filtre par organisation. PostgreSQL refuse les lignes d'une autre organisation. Les clés étrangères interdisent les liens entre organisations.

### 4.1 Verrou 1 : le contexte de requête

Un middleware s'exécute avant tous les autres :

1. Il lit le sous-domaine (`acme-ci.nitro…`), ou l'organisation choisie dans la session.
2. Il charge l'organisation et refuse si elle est `suspended` ou `archived` (page E07 ou un écran dédié).
3. Il vérifie que l'utilisateur a une appartenance `active` dans `organization_user`. Sinon : 404.
4. Il ouvre la transaction et exécute `SET LOCAL app.org_id = '2'`.
5. Il range `OrgContext { id: 2, plan: "standard" }` dans la requête. `authz.rs` lit les rôles de cette seule organisation.

Les tâches de la queue portent `organization_id` et refont l'étape 4 avant de travailler. Le cache préfixe ses clés par `org:2:`. Les fichiers vont dans `public/orgs/2/` (logo, pièces jointes).

### 4.2 Verrou 2 : PostgreSQL (RLS)

```sql
ALTER TABLE teams ENABLE ROW LEVEL SECURITY;
ALTER TABLE teams FORCE ROW LEVEL SECURITY;
CREATE POLICY org_isolation ON teams
  USING (organization_id = current_setting('app.org_id')::bigint)
  WITH CHECK (organization_id = current_setting('app.org_id')::bigint);
```

L'utilisateur de base de l'application (`nitro_app`) n'a pas `BYPASSRLS`. Seul `nitro_platform`, utilisé par la zone Plateforme et les migrations, l'a. Sans `app.org_id`, la requête ne voit aucune ligne.

### 4.3 Verrou 3 : les clés composites

```sql
ALTER TABLE teams ADD UNIQUE (organization_id, id);
ALTER TABLE team_user
  ADD FOREIGN KEY (organization_id, team_id) REFERENCES teams (organization_id, id),
  ADD FOREIGN KEY (organization_id, user_id) REFERENCES organization_user (organization_id, user_id);
```

Un membre d'Acme ne peut ainsi pas être placé dans une équipe de MZ Groupe, même par un bug.

### 4.4 Scénario : Paul (Acme) tente d'ouvrir une équipe de MZ Groupe

| Étape | Ce qui se passe | Résultat |
| --- | --- | --- |
| Paul ouvre `acme-ci.nitro…/admin/teams/31` | l'équipe 31 appartient à l'organisation 1 | — |
| Middleware | `app.org_id = 2`, Paul est actif dans l'organisation 2 | la requête continue |
| Requête `SELECT … FROM teams WHERE id = 31` | la RLS ajoute `organization_id = 2`, aucune ligne | 404, comme J1b-2 |
| Un développeur oublie le filtre dans une nouvelle requête | la RLS filtre quand même | aucune fuite |
| Un import CSV tente `team_user (org 2, team 31)` | la clé composite refuse | erreur d'intégrité, rien n'est écrit |

### 4.5 Les contrôles automatiques (T2-06)

- Chaque table hors liste blanche (plateforme, identité) a `organization_id NOT NULL`, la RLS activée et forcée, et une politique `org_isolation`.
- Un test crée deux organisations, puis appelle chaque route `/admin` de l'une avec un id de l'autre : réponse 404 attendue.
- L'audit enregistre chaque entrée d'un opérateur dans une organisation (`platform.org_entered`), avec le motif.

## 5. Paramètres à trois niveaux

Une valeur se lit du plus précis au plus général : d'abord l'utilisateur, puis l'organisation, puis la plateforme, enfin le défaut du code. L'offre de l'organisation borne ce qu'elle a le droit de choisir.

Chaque clé est déclarée une seule fois dans le code (`settings/enums/setting_key.rs`), avec :

- son type et son défaut ;
- les niveaux où elle se règle (`platform`, `org`, `user`) ;
- sa borne d'offre, s'il y en a une (ex. `plan.limits.max_users`) ;
- son verrou : la plateforme peut imposer une valeur que l'organisation ne peut pas changer.

### 5.1 Occurrences de résolution

| Clé | Défaut du code | Plateforme | Offre de l'organisation | Organisation | Utilisateur | Valeur lue |
| --- | --- | --- | --- | --- | --- | --- |
| `appearance.default_theme` | dark | — | — | light (Acme) | dark (Paul) | **dark** pour Paul, light pour les autres |
| `general.default_locale` | fr | — | — | en (Acme) | non réglé | **en** |
| `auth.password_min_length` | 12 | 12, minimum imposé | — | 10 (Acme) | — | **refusé à l'enregistrement** : 10 < 12 |
| `auth.two_factor_required` | false | — | — | true (MZ Groupe) | — | **true** chez MZ Groupe |
| `modules.stock.enabled` | true | — | `standard` n'inclut pas Stock | true (Acme) | — | **false** : interrupteur grisé, info-bulle « Non inclus dans votre offre » |
| `limits.max_users` | — | — | 50 (`standard`) | — | — | **50** : la 51e invitation affiche « Quota atteint » |
| `auth.sso_microsoft_enabled` | false | — | `entreprise` inclut le SSO | true (MZ Groupe) + son ID de tenant Entra | — | **true**, avec la configuration de MZ Groupe |

### 5.2 Ce qui devient paramétrable par organisation

Général (nom, logo, fuseau, format de date, langue, indicatif), Apparence et Branding, Authentification (2FA, mot de passe, SSO avec ses propres identifiants), Notifications, Modules et ordre de la barre (D-100), widgets de l'accueil (D-101), Référentiels et champs personnalisés, Intégrations (SMTP, SMS, Teams, Slack, clés API, webhooks). Ce sont les écrans S70 à S78 déjà maquettés, sans changement visible, sauf l'interrupteur grisé et la mention d'offre.

Le niveau plateforme ne règle que les défauts, les minimums de sécurité, les offres et les modules existants.

## 6. Zone Plateforme et assistant « Nouvelle organisation »

La zone `/platform` est réservée aux opérateurs (`platform_operators`). Elle réutilise les gabarits de la maquette : Templates/List, Templates/Detail, Templates/Settings et Templates/Modal. Elle ne demande que trois nouveaux composants.

### 6.1 Écrans à maquetter (nouvelle page « 08 · Plateforme », sombre et clair)

| Écran | Gabarit | Composants `packages/ui` |
| --- | --- | --- |
| Plateforme · Organisations · Liste | Templates/List | PageHeader, KpiCard (actives, utilisateurs, suspendues), TableCard, SearchField, FilterMultiSelect, PaginationBar, ActionMenu, BaseBadge |
| Plateforme · Organisations · Fiche | Templates/Detail | TabsBar (Aperçu, Offre et modules, Quotas, Administrateurs, Activité), KpiCard, UserCell, RoleTag |
| Plateforme · Nouvelle organisation (7 étapes) | Templates/Settings | **Stepper**, SettingRow, BaseInput, BaseSelect, BaseSwitch, FileDropzone, ChipInput, **SummaryList**, SaveBar |
| Plateforme · Suspendre une organisation | Templates/Modal | ConfirmDialog, BaseSelect (motif), BaseTextarea |
| Plateforme · Entrer dans l'organisation | Templates/Modal | ConfirmDialog (motif obligatoire), puis le bandeau de l'impersonation U5 |
| Plateforme · Offres | Templates/Settings | TableCard, BaseSwitch par module, BaseInput (quotas) |
| Interactions · Menu utilisateur · Changer d'organisation | (existant) | ActionMenu, BaseAvatar, BaseLogo |

Les trois nouveaux composants sont :

- **Stepper** (organisme) : la liste des étapes avec leur état (à faire, en cours, validée, en erreur), et les boutons Précédent et Suivant.
- **SummaryList** (molécule) : un libellé, une valeur et un lien « Modifier » vers l'étape.
- **SlugInput** (molécule) : le champ sous-domaine, avec le suffixe `.nitro…` et un contrôle de disponibilité.

### 6.2 L'assistant, étape par étape (exemple : création d'Acme Côte d'Ivoire)

| Étape | Champs | Exemple saisi | Contrôles |
| --- | --- | --- | --- |
| 1. Identité | nom, sous-domaine, logo, fuseau, format de date, langue, indicatif | Acme Côte d'Ivoire · `acme-ci` · Africa/Abidjan · dd/MM/yyyy · fr · CI | sous-domaine libre, logo ≤ 2 Mo |
| 2. Apparence | thème par défaut, charte | clair | — |
| 3. Offre et modules | offre, modules activés, quotas | standard · Users, Équipes, Rôles · 50 utilisateurs | un module hors offre est grisé |
| 4. Sécurité | 2FA obligatoire, longueur du mot de passe, SSO | non · 12 · aucun | longueur ≥ minimum de la plateforme |
| 5. Données | référentiels de départ, rôles système | copie des 4 listes système et des rôles Administrateur et Membre | rappel en lecture seule des garanties d'isolation |
| 6. Premier administrateur | e-mail, prénom, nom, envoi | paul.yao@acme.ci · Paul · Yao · invitation par e-mail | e-mail valide ; une identité existante reçoit une nouvelle appartenance |
| 7. Récapitulatif | SummaryList de tout, bouton « Créer l'organisation » | — | tout est créé dans une seule transaction |

Le bouton final exécute dans une seule transaction :

1. Il crée `organizations` (id 2).
2. Il copie les rôles et les listes système.
3. Il écrit les paramètres saisis.
4. Il crée l'appartenance et l'invitation de Paul.
5. Il trace `platform.org_created`.

En cas d'échec, rien n'est créé. Le brouillon de l'assistant est gardé côté client jusqu'à la fin.

## 7. Décisions et ordre de mise en œuvre

Quatre décisions sont à inscrire dans 07, puis le travail se glisse dans LIV-2, avant T2-05 (paramètres).

| N° proposé | Décision | Recommandation | Alternative écartée |
| --- | --- | --- | --- |
| D-124 | Plusieurs organisations par instance (remplace D-030, modifie RG-01) | base partagée + `organization_id` + RLS | une base par organisation : trop lourd à migrer et à sauvegarder |
| D-125 | Identité unique, appartenances multiples | `users` commun, statut et rôles par organisation | un compte par organisation : un même e-mail aurait plusieurs mots de passe |
| D-126 | Adresse de l'organisation | sous-domaine, plus un sélecteur pour les comptes multi-organisations ; sur mobile, choix après la connexion par téléphone | un chemin `/o/acme/…` : complique les routes en trois fichiers (D-095) |
| D-127 | Paramètres à trois niveaux, bornés par l'offre | plateforme, puis organisation, puis utilisateur | des paramètres d'organisation sans bornes |

### 7.1 Ordre proposé

1. Inscrire D-124 à D-127 et mettre à jour 00 (RG-01), 01 (hypothèse), 03 (zone Plateforme) et 05 (schéma).
2. Maquetter la page « 08 · Plateforme » et les trois composants, puis les faire valider.
3. Lot T0 (back-end) : tables de plateforme, `organization_user`, migration des données existantes vers l'organisation 1, middleware, RLS, clés composites, contrôles T2-06.
4. Reprendre J2 et T2-05 (paramètres) directement sur le modèle à trois niveaux.
5. Coder la zone Plateforme et l'assistant.
6. Ajouter le sélecteur d'organisation (web, puis mobile en LIV-8).

### 7.2 Questions ouvertes

- Un opérateur qui entre dans une organisation agit-il en lecture seule par défaut ?
- Faut-il une durée de conservation des données d'une organisation archivée, avant suppression définitive ?
- Quel domaine racine pour les sous-domaines ?
