# 03 — Appflow · Nitro (écrans, routes, parcours)

| Champ | Valeur |
|---|---|
| Version | 0.8 |
| Date | 2026-12-19 |
| Statut | **Validé** par le porteur le 2026-12-19 · v0.3 : **rapproché de `Maquette.pen`** le 2026-12-19 (§9.3), décisions D-085 à D-092 · v0.4 : site vitrine S00, barre latérale de D-096 (M07), zones de D-097 · v0.5 : ordre personnel de la barre (D-099, M08) · v0.6 : ordre dans S74 (D-100, M08 retiré), S79 Accueil (D-101) · v0.7 : lots L3 et L4 maquettés le 2026-12-20 · v0.8 : mobile sans annuaire (D-104), MS10 devient l'accueil, lot L5 maquetté le 2026-12-23 · v0.9 : connexion mobile par téléphone (D-106) |
| Dépend de | 00 (RG), 01 (FR), 02 (routes API, modules), 07 (décisions) |
| Préséance | Le registre 07 fait foi (D-001). |

**Source.** La v0.2 était rédigée à partir de l'historique de construction de la maquette et du PRD, car `Maquette.pen` ne s'ouvrait pas. La v0.3 est **rapprochée du fichier lui-même** (lu le 2026-12-19 : 80 écrans sombres de 1440 × 960 et leurs copies claires, inventaire « Actions et destinations »). Les écarts ont été tranchés par le porteur (D-085 à D-092) et corrigés ici ou dans la maquette (§9.3).

---

## 1. Conventions

| Préfixe | Objet | Exemple |
|---|---|---|
| **Sxx** | Écran (page avec sa propre route) | S20 Liste des utilisateurs |
| **Mxx** | Modale ou panneau ouvert depuis un écran (pas de route propre, sauf mention) | M21 Suspendre un compte |
| **Exx** | État d'un écran (vide, chargement, erreur, confirmation) | E03 Erreur d'enregistrement |
| **Pn** | Parcours de bout en bout | P1 Invitation |

- **Statut maquette** : ✔ maquetté (en sombre et en clair, D-037) · ✚ à maquetter · ≈ maquetté en partie.
- **Zones** (D-097) : `site` (sans connexion : vitrine `/` et écrans d'authentification), `app` (connecté, accueil `/app`), `admin` (connecté et droit `admin.access`, routes sous `/admin`). Côté code, chaque module range ses routes dans `site.rs`, `app.rs` (app et admin) et `api.rs` (D-095).
- **Droits** : noms provisoires `<module>.<action>`. La liste définitive, avec les portées admises, est dans 05.
- Aucune action sans destination (D-042) : chaque action citée au §7 renvoie à un Sxx, Mxx ou Exx.

## 2. Plan de navigation

```text
Barre latérale (72 px, D-094, D-096)          Menu de l'avatar (M01, topbar à droite)
 ├─ ◉ logo                                     ├─ Mon profil ................. S60
 ├─ 🏠 Accueil (fixe) .......... S10 ou S09     ├─ Mes permissions ............ S60, onglet Rôles
 ├─ ── 5 places au plus : les modules les       ├─ Thème sombre / clair ....... direct
 │     plus récents visibles par l'utilisateur  └─ Se déconnecter ............. M05
 │     (aujourd'hui : Utilisateurs S20, Rôles S40,
 │      Audit S50, Paramètres S70)              Topbar : recherche / palette M03 ·
 └─ ⋯ Autres modules (fixe) .... M07             FR / EN (direct) · notifications M02 ·
      n'apparaît que s'il y a plus de 5          avatar M01. Aucun bouton de création
      modules ; s'allume si la page ouverte      global (D-088).
      appartient à un module qui y est rangé

Sous-pages d'un module : onglets dans l'en-tête de page (ex. Utilisateurs | Équipes S30 ;
Paramètres : ORGANISATION Général · Apparence · Modules · Référentiels /
SÉCURITÉ ET ACCÈS Authentification · Notifications · Intégrations, en sous-navigation).

Zone site (sans barre) :  / vitrine S00 ──« Se connecter »──▶ S01 ──▶ S02 ──▶ S10 (admin.access) ou S09
```

Les entrées sans droit sont masquées (FR-106). Une URL ouverte directement sans droit donne E05 (403).

---

## 3. Écrans (Sxx)

### 3.1 Site et authentification (zone `site`)

Gabarit commun en deux panneaux (04 §3.3) : formulaire à gauche, panneau de marque à droite.

| Id | Écran | Route | FR | Maquette |
|---|---|---|---|---|
| S00 | Site vitrine (présentation, « Se connecter » ; « Accéder à mon espace » si connecté) | `/` | FR-107 | ✔ Site · Vitrine |
| S01 | Connexion (e-mail et mot de passe, boutons Google et Microsoft si activés) | `/login` | FR-001, FR-004 | ✔ Site · Connexion |
| S02 | Code 2FA (TOTP ou code de secours) | `/two-factor-challenge` | FR-007 | ✔ Site · Code 2FA |
| S03 | Mot de passe oublié | `/forgot-password` | FR-003 | ✔ Site · Mot de passe oublié |
| S04 | Nouveau mot de passe | `/reset-password/{token}` | FR-003 | ✔ Site · Nouveau mot de passe |
| S05 | Accepter une invitation (prénom et nom pré-remplis et modifiables, D-113 ; définir le mot de passe ou lier un compte SSO) | `/invitations/{token}` | FR-005 | ✔ Site · Accepter une invitation |
| S06 | Activation obligatoire de la 2FA (zone `app` : déjà connecté) | `/two-factor/setup` | FR-009 | ✔ Site · 2FA obligatoire |
| S07 | Changer le mot de passe temporaire (zone `app` : déjà connecté ; nouveau mot de passe, confirmation, prénom et nom ; « Se déconnecter ») — obligatoire tant que `must_change_password` (D-114) | `/password/change` | FR-058 | ✔ Site · Changer le mot de passe (S07) |

### 3.2 Socle et transverses

| Id | Écran | Route | Droit | FR | Maquette |
|---|---|---|---|---|---|
| S09 | Accueil de la zone app (pour un utilisateur sans droit d'administration) : widgets de `home.layout.app` (D-101), par défaut « Mes raccourcis » (D-103) | `/app` | connecté | FR-100, FR-110 | ✔ Accueil membre |
| S10 | Tableau de bord admin : widgets de `home.layout.admin` (D-101) | `/admin` | un droit admin quelconque | FR-100, FR-110 | ✔ Pages/Tableau de bord |

### 3.3 Utilisateurs

| Id | Écran | Route | Droit | FR | Maquette |
|---|---|---|---|---|---|
| S20 | Liste des utilisateurs (recherche, filtres rôle, équipe, statut, « Sans 2FA », tri, pagination, sélection) | `/admin/users` | `users.view` | FR-050, FR-060, FR-061 | ✔ Users · Liste, filtre Rôles, liste filtrée Sans 2FA |
| S21 | Fiche · Profil (édition en ligne, M28 ; responsable hiérarchique, langue, fuseau horaire, identifiant interne, D-091) | `/admin/users/{id}` | `users.view` | FR-053, FR-063 | ✔ Fiche · Profil |
| S28 | Fiche · Rôles (rôles directs et hérités, droits effectifs) | `/admin/users/{id}/roles` | `users.view` | FR-057 | ✔ Fiche · Rôles |
| S22 | Fiche · Équipes | `/admin/users/{id}/teams` | `users.view` | FR-054 | ✔ Fiche · Équipes |
| S23 | Fiche · Sessions | `/admin/users/{id}/sessions` | `users.view` | FR-055 | ✔ Fiche · Sessions |
| S24 | Fiche · Activité | `/admin/users/{id}/activity` | `audit.view` | FR-056 | ✔ Fiche · Activité |
| S25 | Inviter des utilisateurs : envoyer une invitation par email ou créer les comptes maintenant (D-113) | `/admin/users/invite` | `users.invite` | FR-051 | ✔ Users · Invitation (téléphones mobiles facultatifs, D-106), Users · Invitation · Créer les comptes |
| S26 | Importer des utilisateurs | `/admin/users/import` | `users.import` | FR-052 | ✔ Importer, Import terminé |
| S27 | Invitations en attente (renvoyer, révoquer) | `/admin/users/invitations` | `users.invite` | FR-051 | ✔ (onglet « Invitations » de S20) |

### 3.4 Équipes

| Id | Écran | Route | Droit | FR | Maquette |
|---|---|---|---|---|---|
| S30 | Liste des équipes, vue grille ou liste (le choix est mémorisé) | `/admin/teams` | `teams.view` | FR-070 | ✔ Équipes, Équipes · Vue liste |
| S31 | Détail d'une équipe (membres, rôle par défaut, responsable) | `/admin/teams/{id}` | `teams.view` | FR-072 | ✔ Équipe · Finance |

### 3.5 Rôles et audit

| Id | Écran | Route | Droit | FR | Maquette |
|---|---|---|---|---|---|
| S40 | Liste des rôles | `/admin/roles` | `rbac.view` | FR-080 | ✔ Roles · Liste |
| S41 | Éditeur de rôle (droits par module, portées, panneau « En clair ») | `/admin/roles/{id}/edit` | `rbac.manage` | FR-082, FR-083 | ✔ Roles · Éditeur |
| S42 | Comparaison de deux rôles (les deux rôles se choisissent dans l'écran) | `/admin/roles/compare?a={id}&b={id}` | `rbac.view` | FR-084 | ✔ Roles · Comparaison |
| S43 | Demandes d'accès (à traiter, traitées) | `/admin/roles/access-requests` (sans onglet de module : bouton « Demandes d'accès · N » de S40, Ctrl K, puis la cloche avec T7-02, D-120) | `rbac.manage` | FR-087 | ✔ (page 09, onglets « À traiter » et « Traitées ») |
| S50 | Journal d'audit | `/admin/audit` | `audit.view` | FR-090 | ✔ Audit |
| S51 | Détail d'une entrée d'audit (avant/après) | `/admin/audit/{id}` (panneau latéral) | `audit.view` | FR-091 | ✔ Audit avec détail |

### 3.6 Mon compte (zone `app`)

| Id | Écran | Route | FR | Maquette |
|---|---|---|---|---|
| S60 | Mon profil = **la fiche utilisateur appliquée à soi-même** (D-087) : onglets Profil (avec mot de passe et 2FA), Rôles (« Mes permissions », lecture), Équipes, Sessions, Activité. Thème dans M01, langue dans la topbar | `/account` (onglets `/account/roles`, `/account/sessions`…) | FR-006, FR-008, FR-010, FR-011, FR-012 | ✔ gabarit partagé (Fiche · Kofi Diallo) |

Il n'y a plus d'écrans de compte séparés (sécurité, sessions, préférences) : D-087.

### 3.7 Paramètres (zone `admin`, sous-navigation commune, barre d'enregistrement FR-025)

| Id | Écran | Route | Droit | FR | Maquette |
|---|---|---|---|---|---|
| S70 | Général | `/admin/settings/general` | `settings.update` | FR-020 | ✔ (dont l'indicatif téléphonique par défaut, D-106) |
| S71 | Apparence | `/admin/settings/appearance` | `settings.update` | FR-021 | ✔ |
| S72 | Authentification | `/admin/settings/authentication` | `settings.update` | FR-022 | ✔ (avec Save Bar ; Google et Microsoft ouvrent M71, M72) |
| S73 | Notifications | `/admin/settings/notifications` | `settings.update` | FR-023 | ✔ |
| S74 | Modules : activation **et ordre de la barre latérale** (glisser ou ↑ ↓, 5 premiers actifs dans la barre, les suivants sous ⋯, aperçu de la barre, ordre par défaut ; D-100) | `/admin/settings/modules` | `settings.update` | FR-024, FR-109 | ✔ Settings · Modules |
| S75 | Référentiels (Postes, Sites, Motifs de suspension, Motifs de départ ; champs personnalisés) | `/admin/settings/references` | `settings.references` | FR-030, FR-033 | ✔ |
| S76 | Détail d'une liste (valeurs réordonnables) | `/admin/settings/references/{code}` | `settings.references` | FR-031, FR-032 | ✔ Référentiels · Postes |
| S77 | Intégrations (communication, clés API, webhooks) | `/admin/settings/integrations` | `integrations.manage` | FR-040 à FR-044 | ✔ |
| S78 | Branding (charte de l'organisation, couleurs fixes, sans copie claire) | `/admin/settings/appearance/branding` | `settings.update` | FR-020, FR-021 | ✔ Pages/Branding (rattachée à Apparence) |
| S79 | Accueil : disposition des widgets de l'accueil admin et de l'accueil membre (choix de la zone, grille de 4 colonnes, catalogue par module, taille 1/2/4, retirer, disposition par défaut ; D-101) | `/admin/settings/home` | `settings.update` | FR-110 | ✔ Settings · Accueil |

---

## 4. Modales et panneaux (Mxx)

| Id | Modale | Ouverte depuis | Droit | FR | Maquette |
|---|---|---|---|---|---|
| M01 | Menu de l'avatar : Mon profil, Mes permissions, Thème, Se déconnecter | topbar | connecté | FR-012 | ✔ Interactions · Menu utilisateur |
| M02 | Panneau de notifications | topbar | connecté | FR-101 | ✔ Organisms/Notifications Panel |
| M03 | Palette de commandes | topbar, raccourci `Ctrl+K` | connecté | FR-102 | ✔ Organisms/Command Palette |
| M04 | Infobulle d'icône | barre latérale et icônes seules | — | FR-105 | ✔ Interactions · Tooltip sidebar |
| M05 | Confirmer la déconnexion | M01 | connecté | FR-002 | ✔ Interactions · Déconnexion |
| M06 | Demande d'accès (droit manquant, rôles actuels, message facultatif) | E05 | connecté | FR-103 | ✔ (fenêtre M06, D-120) |
| M07 | Autres modules : liste des modules rangés sous ⋯ (icône, libellé), dans l'ordre de S74, le module ouvert en surbrillance | barre latérale, icône ⋯ | connecté | FR-108 | ✔ Coque · Stock › Articles (exemple L6) |
| M20 | Menu d'actions d'une ligne (Fiche, Réinitialiser, Suspendre ; « Naviguer en tant que » au lot L4) | S20 | selon l'action | FR-061 | ✔ |
| M21 | Suspendre un compte (motif obligatoire, date de fin facultative). La réactivation est une action directe depuis E21, sans fenêtre | S21, M20 | `users.suspend` | FR-059 | ✔ |
| M23 | Réinitialiser le mot de passe : envoyer un lien par email, ou générer un mot de passe temporaire (D-114) | S21, M20 | `users.reset_password` | FR-058 | ✔ Réinitialiser, Réinitialiser · Mot de passe temporaire |
| M24 | Ajouter un rôle | S28 | `rbac.assign` | FR-057 | ✔ |
| M25 | Retirer un rôle (rôle direct seulement) | S28 | `rbac.assign` | FR-057 | ✔ |
| M26 | Déconnecter toutes les sessions (fermer une seule session est direct) | S23 | `users.update` | FR-055 | ✔ |
| M27 | Ajouter à une équipe | S22 | `teams.manage_members` | FR-054 | ✔ |
| M28 | Édition en ligne du profil, avec barre d'enregistrement (pas de fenêtre) | S21, S60 | `users.update` (connecté pour S60) | FR-053, FR-011 | ✔ Fiche · Profil (champ « Téléphone mobile », D-106) |
| M29 | Actions groupées : **Attribuer un rôle · Changer d'équipe · Suspendre · Désactiver** (barre et confirmations ; Désactiver demande un motif de départ et exclut son propre compte, D-085) | S20, sélection | `rbac.assign`, `teams.manage_members`, `users.suspend` | FR-060 | ✔ Actions groupées · Désactiver |
| M30 | Créer une équipe | S30 | `teams.create` | FR-071 | ✔ |
| M31 | Modifier une équipe (nom, description, rôle par défaut, champs personnalisés) | S31 | `teams.update` | FR-071 | ✔ |
| M32 | Ajouter des membres | S31 | `teams.manage_members` | FR-073 | ✔ |
| M33 | Retirer un membre (confirmation simple, sans saisie : le champ de saisie est masqué dans la maquette ; refusé pour le responsable tant qu'un autre n'est pas désigné, RG-24) | S31 | `teams.manage_members` | FR-073 | ✔ |
| M34 | Supprimer une équipe (saisie du nom en majuscules) | S31 | `teams.delete` | FR-074 | ✔ |
| M40 | Nouveau rôle | S40 | `rbac.manage` | FR-081 | ✔ |
| M41 | Dupliquer un rôle | S40, S41 | `rbac.manage` | FR-081 | ✔ |
| M42 | Copier les droits depuis un rôle | S41 | `rbac.manage` | FR-081 | ✔ |
| M43 | Supprimer un rôle (refus si attribué, avec le nombre d'utilisateurs et d'équipes) | S40, S41 | `rbac.manage` | FR-085 | ✔ (Suppression de rôle) |
| M45 | Traiter une demande d'accès (accorder par un rôle, refuser) | S43, M02 | `rbac.manage` | FR-087 | ✔ (choix du rôle, message facultatif au demandeur) |
| M50 | Exporter le journal (CSV, filtres en cours ; PDF « Bientôt », D-119) | S50 | `audit.export` | FR-092 | ✔ Audit · Exporter |
| M61 | Activer la 2FA (QR code, code, codes de secours) | S60, S06 | connecté | FR-006 | ✔ Mon profil · M61 |
| M62 | Désactiver la 2FA ou régénérer les codes (mot de passe exigé ; désactivation grisée si un rôle l'exige, D-117) | S60 | connecté | FR-008 | ✔ Mon profil · M62 |
| M63 | Changer son mot de passe (actuel, nouveau, confirmation ; les autres sessions sont fermées) | S60 | connecté | FR-011 | ✔ Changer le mot de passe |
| M64 | Réinitialiser la double authentification d'un utilisateur (lien de la carte Sécurité de S21) : secret et codes de secours effacés, case « Déconnecter ses sessions actives » cochée par défaut ; il la reconfigure à sa prochaine connexion (S06 si elle est exigée, D-117). Aussi proposée comme case dans M23. Ni sur soi-même, ni sur un super admin sauf par un super admin (D-121) | S21, M23 | `users.reset_two_factor` | FR-008 | ✔ Fiche · Réinitialiser la double authentification, Fiche · Double authentification réinitialisée |
| M70 | Quitter sans enregistrer ? | toute page S70 à S77 | — | FR-025 | ✔ (sur S74, « Rester sur la page » ou « Quitter sans enregistrer ») |
| M71 | Configurer le SSO Google Workspace | S72 | `settings.update` | FR-004, FR-022 | ✔ Authentification · Google Workspace |
| M72 | Configurer le SSO Microsoft Entra ID | S72 | `settings.update` | FR-004, FR-022 | ✔ Authentification · Microsoft Entra ID |
| M75 | Nouvelle valeur de référentiel | S76 | `settings.references` | FR-031 | ✔ |
| M76 | Modifier une valeur (code verrouillé si utilisée) | S76 | `settings.references` | FR-031, FR-032 | ✔ |
| M77 | Nouveau champ personnalisé (Texte, Nombre, Date, Liste, Oui/Non, Fichier ; options du type ; « afficher dans le tableau » ; visibilité par rôles, D-090) | S75 | `settings.custom_fields` | FR-033 | ✔ |
| M78 | Modifier un champ personnalisé | S75 | `settings.custom_fields` | FR-033 | ✔ |
| M80 | Configurer le SMTP (avec test) | S77 | `integrations.manage` | FR-040 | ✔ |
| M81 | Configurer le SMS (avec test) | S77 | `integrations.manage` | FR-041 | ✔ |
| M82 | Configurer Teams | S77 | `integrations.manage` | FR-042 | ✔ |
| M83 | Connecter Slack | S77 | `integrations.manage` | FR-042 | ✔ |
| M84 | Créer une clé API | S77 | `integrations.api_keys` | FR-043 | ✔ |
| M85 | Clé créée (secret affiché une fois) | M84 | `integrations.api_keys` | FR-043 | ✔ |
| M86 | Révoquer une clé API | S77 | `integrations.api_keys` | FR-043 | ✔ |
| M87 | Ajouter ou modifier un webhook (même formulaire) | S77 | `integrations.webhooks` | FR-044 | ✔ |
| M88 | Supprimer un webhook | S77 | `integrations.webhooks` | FR-044 | ✔ (bouton « Supprimer » ajouté à la ligne du webhook dans S77) |
| M89 | Résultat d'un test (SMTP, SMS, Teams, Slack, webhook) | M80 à M83, M87 | `integrations.manage` | FR-040 à FR-044 | ✔ (échec avec la clé de l'erreur, succès ; exemple SMTP) |
| M90 | Bandeau d'impersonation (« Vous naviguez en tant que… », Revenir) | toutes les pages pendant l'impersonation | — | FR-062 | ✔ (D-044 ; bandeau en haut de page, « Revenir à mon compte ») |
| M91 | Confirmer l'impersonation | M20 | `users.impersonate` | FR-062 | ✔ (D-044 ; entrée « Naviguer en tant que » ajoutée à M20) |

## 5. États (Exx)

| Id | État | S'applique à | FR | Maquette |
|---|---|---|---|---|
| E01 | Liste vide (avec l'action principale en appel) | toute liste | FR-104 | ✔ |
| E02 | Chargement (lignes squelettes) | toute liste ou fiche | FR-104 | ✔ |
| E03 | Erreur d'enregistrement (saisie conservée) | tout formulaire | FR-026 | ✔ |
| E04 | Erreur de chargement (réessayer) | toute liste ou fiche | FR-104 | ≈ (à confirmer) |
| E05 | Accès refusé (403) + bouton de demande d'accès | toute route | FR-103 | ✔ |
| E06 | Demande envoyée | après M06 | FR-103 | ✔ |
| E07 | Page introuvable (404) | toute route | — | ✔ (« Page précédente », « Retour à l'accueil ») |
| E20 | Liste filtrée « Sans 2FA » | S20 | FR-050 | ✔ |
| E21 | Compte suspendu ou désactivé (bandeau sur la fiche avec motif, bouton Réactiver direct, actions réduites) | S21 à S24, S28 | FR-059 | ✔ suspendu ; ✔ désactivé (bandeau avec date, auteur et motif ; « Réactiver ») |
| E22 | Import terminé (lignes créées, lignes rejetées avec motif) | S26 | FR-052 | ✔ |
| E23 | Invitation expirée ou invalide | S05 | FR-005 | ✔ Site · Invitation invalide |
| E24 | Mots de passe temporaires affichés une seule fois (Copier, Copier tout, « J'ai copié ou transmis »), D-114 | S25 (création), M23 | FR-051, FR-058 | ✔ Comptes créés (E24), Fiche · Mot de passe temporaire (E24) |
| E30 | Équipe créée (confirmation) | S30, après M30 | FR-071 | ✔ (Équipe créée · Achats) |
| E70 | Modifications non enregistrées (barre d'enregistrement visible) | S70 à S77 | FR-025 | ✔ |

---

## 6. Parcours

**P1 — Inviter puis accepter** (FR-051, FR-005, RG-02, RG-15)
S20 → « Inviter » → S25 (adresses, rôles, équipes) → Envoyer → retour S20 avec un message flash, et l'invitation apparaît dans S27 → *(mail mis en file, D-067)* → l'invité ouvre `/invitations/{token}` → S05 → mot de passe ou SSO → S06 si la 2FA est obligatoire → S09 (`/app`) ou S10 (`/admin`) selon ses droits. Variante : jeton expiré → E23 → l'admin renvoie depuis S27.

**P2 — Connexion avec 2FA** (FR-001, FR-007, FR-009)
S01 → mot de passe correct → 2FA active ? oui → S02 → code correct → page demandée. 2FA obligatoire mais pas encore activée → S06 (M61) → page demandée. Compte suspendu ou désactivé → message sur S01 (CA-01).

**P3 — Suspendre puis réactiver** (FR-059, RG-03, RG-08, RG-09, RG-14)
S20 → M20 « Suspendre » (ou S21 → « Suspendre ») → M21 (motif) → Confirmer → E21 sur S21, sessions et jetons coupés. Refus si c'est le dernier super-administrateur ou soi-même (message dans M21). Réactiver : bouton du bandeau E21, effet direct.

**P3 bis — Désactiver au départ d'une personne** (FR-060, D-085, RG-14)
S20 → cocher une ou plusieurs lignes → M29 « Désactiver » → motif de départ → Confirmer → comptes `désactivé`, sessions et jetons coupés, un audit par compte. Son propre compte est exclu de la sélection. Réactiver : S21 → bandeau E21.

**P4 — Donner des droits par une équipe** (FR-071, FR-082, RG-05, RG-07)
S40 → M40 « Nouveau rôle » → S41 (droits et portées, « En clair ») → Enregistrer → S31 → M31 (rôle par défaut) → les membres héritent du rôle → S21 d'un membre : rôle affiché « hérité de Finance », sans bouton Retirer (CA-12).

**P5 — Demande d'accès** (FR-103, FR-087, D-045)
Lien vers un écran sans droit → E05 → M06 (message) → E06 → notification M02 aux détenteurs de `rbac.manage` (à partir de T7-02 ; d'ici là S43 s'ouvre par Ctrl K, D-120) → S43 → M45 → accorder (choix d'un rôle, équivalent de M24) ou refuser → notification au demandeur.

**P6 — Configurer l'envoi de mails** (FR-040, D-043)
S77 → « Configurer » SMTP → M80 → Enregistrer et tester → M89 (succès ou erreur avec la clé de l'erreur).

**P7 — Importer** (FR-052, D-057)
S20 → « Importer » → S26 (fichier, aperçu des colonnes) → Lancer → E22 → les lignes valides apparaissent dans S27.

**P8 — Modifier un paramètre** (FR-025, FR-026)
S70 → modification → E70 → Enregistrer (→ message) ou Annuler. Quitter la page → M70. Échec serveur → E03.

**P9 — Mobile : connexion SSO** (FR-004, FR-013, D-066)
MS01 → « Google » → navigateur système → retour `nitro://auth?code=…` → échange du code → MS10.

## 7. Inventaire des actions et de leurs destinations

Cet inventaire reprend celui de la maquette (« Inventaire · Actions et destinations », page 03 · Organisms), rapproché ligne à ligne le 2026-12-19, et le complète avec les écrans ✚. « direct » = effet immédiat sur place, sans fenêtre.

| Écran | Action | Destination |
|---|---|---|
| Topbar | Recherche / `Ctrl+K` | M03 |
| Topbar | Cloche | M02 |
| Topbar | FR / EN | direct (langue de l'interface, enregistrée) |
| Topbar | Avatar | M01 |
| M01 | Mon profil · Mes permissions · Thème · Se déconnecter | S60 · S60 onglet Rôles · direct · M05 |
| M02 | Ligne de notification · Roue | écran concerné · S73 |
| Barre latérale | Accueil · Icônes de modules (5 au plus) · ⋯ | S10 ou S09 · M04 puis la page du module · M07 |
| M07 | Ligne d'un module | page du module |
| S00 | Se connecter · Accéder à mon espace | S01 · S10 ou S09 |
| S01 | Se connecter · Mot de passe oublié · Google · Microsoft · Œil du mot de passe | S02 / S10 / S09 · S03 · SSO · direct (infobulle) |
| S02 | Valider · Utiliser un code de secours | page demandée · direct (bascule du champ) |
| S03 | Envoyer le lien · Retour à la connexion | message « lien envoyé » · S01 |
| S04 | Enregistrer le mot de passe | S01 (message flash) |
| S05 | Créer mon compte · Google · Microsoft | S06 ou S09 / S10 |
| S09 | Ligne de « Mes raccourcis » · Voir tout | page du module · M07 |
| S10 | Cartes d'indicateurs (utilisateurs, sans 2FA, invitations, demandes) · Boutons « À traiter » · Journal d'audit · Rôles | S20 filtrée · E20 · S27 · S43 · S77 / S23 · S50 · S40 |
| S20 | Inviter · Importer · Filtres · Ligne · Menu de ligne · Sélection | S25 · S26 · E20 / filtres · S21 · M20 · M29 |
| S20 | Onglet Équipes | S30 |
| M20 | Fiche · Réinitialiser · Suspendre · Naviguer en tant que | S21 · M23 · M21 · M91 |
| M29 | Attribuer un rôle · Changer d'équipe · Suspendre · Désactiver | confirmation de M29 dans chaque cas |
| S21 | Champ modifié · Réinitialiser · Suspendre / Réactiver | M28 · M23 · M21 / direct |
| S21 | Onglets Profil · Rôles · Équipes · Sessions · Activité | S21 · S28 · S22 · S23 · S24 |
| S28 | Ajouter un rôle · × (retirer) | M24 · M25 |
| S22 | Ajouter à une équipe · Voir l'équipe | M27 · S31 |
| S23 | Déconnecter toutes les sessions · Fermer une session | M26 · direct |
| S24 | Ligne d'activité · Ouvrir le journal d'audit | S51 · S50 filtré sur la personne |
| S25 | Envoyer (invitation) · Créer les comptes · Annuler | S20 (flash) · E24 · S20 |
| E24 | Copier · Copier tout · Terminé | presse-papiers et message « Copié » · idem · S20 ou S21 |
| S07 | Enregistrer et continuer · Se déconnecter | S09 / S10 · S01 |
| S26 | Lancer l'import | E22 |
| S27 | Renvoyer · Révoquer | message flash · confirmation « Révoquer une invitation » |
| S30 | Créer une équipe · Vue grille/liste (mémorisée) · Carte ou ligne | M30 · S30 · S31 |
| S31 | Modifier · Ajouter des membres · Retirer un membre · Supprimer | M31 · M32 · M33 · M34 |
| S40 | Nouveau rôle · Comparer deux rôles · Ligne · Dupliquer · Supprimer | M40 · S42 · S41 · M41 · M43 |
| S41 | Copier depuis un rôle · Cases et portées · Enregistrer · Supprimer | M42 · barre d'enregistrement · message flash · M43 |
| S43 | Traiter | M45 |
| S50 | Filtres · Ligne · Exporter | S50 · S51 · M50 |
| S70 à S77, S79 | Champ modifié · Enregistrer · Annuler · Quitter la page | E70 · message / E03 · E70 fermé · M70 |
| S74 | Interrupteur d'un module · Glisser une ligne · ↑ ↓ · Ordre par défaut | E70 (modification en attente) · E70 · E70 · E70 |
| S79 | Zone (admin / membre) · Glisser un widget du catalogue · Déplacer · Taille 1/2/4 · ✕ Retirer · Disposition par défaut | direct (autre disposition affichée) · E70 · E70 · E70 · E70 · E70 |
| S70, S71, S77 | Logo · Tester · Interrupteurs | sélecteur de fichier · notification · direct |
| S72 | Google · Microsoft | M71 · M72 |
| S75 | Nouveau champ · Modifier un champ · Nom d'une liste | M77 · M78 · S76 |
| S76 | Nouvelle valeur · Modifier · Réordonner (glisser) · Activer/désactiver | M75 · M76 · enregistrement immédiat · enregistrement immédiat |
| S77 | Configurer SMTP · SMS · Teams · Slack | M80 · M81 · M82 · M83 |
| S77 | Créer une clé · Révoquer | M84 → M85 · M86 |
| S77 | Ajouter / modifier un webhook · Supprimer | M87 · M88 |
| M80 à M83, M87 | Tester | M89 |
| S60 | Activer la 2FA · Désactiver / régénérer les codes | M61 · M62 |
| E05 | Demander l'accès · Retour | M06 → E06 · S10 |
| E01 | Réinitialiser les filtres | liste complète |
| M90 | Revenir à mon compte | page d'où l'impersonation est partie |

## 8. Écrans mobiles (D-054, D-065, D-104)

Tous ✔ : maquettés le 2026-12-23 sur la page « 10 · Mobile », sombre et clair, avec les mêmes jetons (D-064). MS03 a son état « Lien envoyé », MS40 son état « Demande envoyée » ; MS30 ouvre « Modifier mon profil » (écran poussé), « Changer le mot de passe » et « Se déconnecter ? » (feuilles du bas) ; MS31 s'ouvre depuis MS30 ; ME01 à ME03 sont montrés sur MS20.

| Id | Écran | Route Expo Router | FR |
|---|---|---|---|
| MS01 | Connexion (numéro de téléphone avec indicatif, mot de passe, Google, Microsoft ; état d'erreur) | `(auth)/login` | FR-001, FR-004 |
| MS02 | Code 2FA | `(auth)/two-factor` | FR-007 |
| MS03 | Mot de passe oublié (numéro ; lien envoyé à l'e-mail du compte) | `(auth)/forgot-password` | FR-003 |
| MS04 | 2FA obligatoire : renvoi vers le web (l'activation se fait sur le web en v1) | `(auth)/two-factor-required` | FR-009 |
| MS10 | Accueil : notifications non lues, sécurité du compte | `(app)/index` | FR-111 |
| MS20 | Notifications | `(app)/notifications` | FR-101 |
| MS30 | Moi : profil, déconnexion | `(app)/me/index` | FR-011, FR-002 |
| MS31 | Préférences : thème, langue | `(app)/me/preferences` | FR-012 |
| MS40 | Accès refusé + demande d'accès | `forbidden` | FR-103 |
| ME01 à ME03 | États vide, chargement, erreur | tous | FR-104 |

---

## 9. Écarts entre la maquette et le PRD

### 9.1 Écrans à maquetter (les ✚ ci-dessus)

Comme ces écrans sont exigés par 01 et absents de la maquette, la règle « aucune action décorative » (D-042) demande de les maquetter avant de les construire. Ils sont groupés en lots :

| Lot | Écrans |
|---|---|
| L1 Authentification | S01 à S06, E23 — **maquetté le 2026-12-19** (page 05, gabarit à deux panneaux) |
| L6 Vitrine et coque | S00, barre latérale de D-096, M07, exemple de module à onglets — **maquetté le 2026-12-19** |
| L2 Mon compte | M61, M62 (fenêtres de la 2FA ouvertes depuis S60) ; S60 lui-même est le gabarit partagé de la fiche (D-087) — **maquetté le 2026-12-19** |
| L3 Compléments admin | S09, S27, S43, M45, M70, M88, M89, E07, bandeau « Compte désactivé » de E21, confirmation « Révoquer une invitation » — **maquetté le 2026-12-20** (pages 05, 06, 07, 09) |
| L4 Impersonation | M90, M91 (D-044) — **maquetté le 2026-12-20** (page 07) |
| L5 Mobile | MS01 à MS04, MS10, MS20, MS30, MS31, MS40, ME01 à ME03 (MS11 à MS13 retirés par D-104) — **maquetté le 2026-12-23** (page 10) |
| L7 Comptes et mots de passe (U3a) | S25 « Créer les comptes maintenant », E24 (création et M23), M23 « Mot de passe temporaire », S07, prénom et nom dans S05 (D-113, D-114) — **maquetté le 2026-12-25**, à valider (pages 05 et 07) |
| L8 Réinitialisation de la 2FA | Lien « Réinitialiser la double authentification » de la carte Sécurité (S21), M64 et son résultat, droit `users.reset_two_factor` dans les grilles (S28, S41), case de M23 (D-121) — **maquetté et validé le 2026-12-26, codé le 2026-12-26**, en attente de « vérifie L8 » (pages 07 et 09) |

### 9.2 Points de la maquette sans exigence dans 01

| Élément | Proposition |
|---|---|
| Page Branding | Rattachée à Apparence (S78) |
| Liste « Statuts client » (première version des référentiels) | Retirée : aucune trace dans la maquette au 2026-12-19 |
| Motifs de départ, statut Désactivé, rôles système, types de champs détaillés, responsable hiérarchique, fuseau horaire | Repris dans la documentation : D-085 à D-091 |

### 9.3 Rapprochement avec la maquette (fait le 2026-12-19)

| Point | Résultat |
|---|---|
| Inventaire face au §7 | Rapproché ligne à ligne ; §7 mis à jour (FR/EN, Mes permissions, actions directes, SSO, journal filtré) |
| Les 4 actions groupées (M29) | Attribuer un rôle · Changer d'équipe · Suspendre · Désactiver ; « Supprimer définitivement » remplacé par « Désactiver » dans la maquette (D-052, D-085) |
| M28, M44, E04 | M28 = édition en ligne avec barre d'enregistrement ; M44 retiré (le choix se fait dans S42) ; E04 reste ≈ |
| Mon compte | Gabarit partagé : fiche utilisateur appliquée à soi (D-087) ; ancienne réactivation en fenêtre retirée (action directe) |
| Branding (S78) | Rattachée à Apparence |
| Nombre d'écrans | 80 écrans sombres et leurs copies claires (Branding exceptée) |
| Corrections faites dans la maquette | boutons principaux en `accent-strong` (D-070), textes au vouvoiement (D-072), « Nouvelle tâche » retiré de la topbar (D-088), confirmations « Tape … » devenues « Saisissez … » |

## 10. Traçabilité FR → écrans

| FR | Écrans | FR | Écrans |
|---|---|---|---|
| FR-001 | S01, MS01 | FR-053 | S21, M28 |
| FR-002 | M05, MS30 | FR-054 | S22, M27 |
| FR-003 | S03, S04, MS03 | FR-055 | S23, M26 |
| FR-004 | S01, M71, M72, MS01 | FR-056 | S24 |
| FR-005 | S05, E23 | FR-057 | S28, M24, M25 |
| FR-006 | S60, M61 | FR-058 | M23 |
| FR-007 | S02, MS02 | FR-059 | M21, E21 |
| FR-008 | S60, M62 | FR-060 | M29 |
| FR-009 | S06, MS04 | FR-061 | M20 |
| FR-010 | S60, S23 | FR-062 | M90, M91 |
| FR-011 | S60, M28, MS30 | FR-063 | S21 |
| FR-012 | M01, topbar, MS31 | FR-070 | S30 |
| FR-013 | MS01, MS30 | FR-071 | M30, M31, E30 |
| FR-020 | S70, S78 | FR-072 | S31 |
| FR-021 | S71, S78 | FR-073 | M32, M33 |
| FR-022 | S72, M71, M72 | FR-074 | M34 |
| FR-023 | S73 | FR-080 | S40 |
| FR-024 | S74 | FR-081 | M40, M41, M42 |
| FR-025 | E70, M70 | FR-082 | S41 |
| FR-026 | E03 | FR-083 | S41 |
| FR-030 | S75 | FR-084 | S42 |
| FR-031 | S76, M75, M76 | FR-085 | M43 |
| FR-032 | M76 | FR-086 | S41 |
| FR-033 | S75, M77, M78 | FR-087 | S43, M45 |
| FR-034 | S21, S60, M31 | FR-090 | S50 |
| FR-040 | S77, M80, M89 | FR-091 | S51 |
| FR-041 | M81 | FR-092 | M50 |
| FR-042 | M82, M83 | FR-100 | S09, S10 |
| FR-043 | M84, M85, M86 | FR-101 | M02, MS20 |
| FR-044 | M87, M88 | FR-102 | M03 |
| FR-050 | S20, E20 | FR-103 | E05, M06, E06, MS40 |
| FR-051 | S25, S27 | FR-104 | E01, E02, E04, ME01 à ME03 |
| FR-052 | S26, E22 | FR-105 | M04 |
| | | FR-106 | toutes (masquage), E05 |
| | | FR-107 | S00 |
| | | FR-108 | M07, barre latérale |
| | | FR-109 | S74, barre latérale |
| | | FR-110 | S79, S09, S10 |
| | | FR-111 | MS10 |
