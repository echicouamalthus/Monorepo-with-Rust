# 06 — Plan d'implémentation · Nitro

| Champ | Valeur |
|---|---|
| Version | 0.7 |
| Date | 2026-12-19 |
| Statut | **Validé** par le porteur le 2026-12-19 · v0.3 : rapprochement avec la maquette (D-085 à D-092) · v0.4 : T1-06, TM-06, T8-05 (D-095 à D-098) · v0.5 : ordre personnel de la barre dans T1-01 (D-099) · v0.6 : ordre dans T6-01 (D-100), T7-06 widgets (D-101 à D-103) · v0.7 : TM-03 et TM-04 faits · v0.8 : T1-07 (D-105), T8-03 accueil mobile (D-104), TM-05 fait · v0.9 : téléphone (D-106) dans T3-05, T4-04, T6-01, T8-02 · v0.10 : module utilisateurs d'abord, lots U1 à U4 (D-109) · v0.11 : contenu de U2 (D-110, D-111) · v0.12 : U3 en deux lots, S07 et E24 (D-112 à D-115) |
| Dépend de | 01 (FR, SEC, NFR, CA), 02 (modules), 03 (écrans), 05 (schéma, droits, codes), 07 |
| Contrôle | `bun scripts/couverture.ts` vérifie que chaque identifiant de 01 et de 03 est couvert par une tâche de ce document (§3), et que chaque D et RG cité existe (D-004) |
| Préséance | Le registre 07 fait foi (D-001). |

---

## 1. Principes

1. **Tâche = unité de travail livrable** (`Tn-nn`) : elle compile, ses tests passent, et elle laisse l'application utilisable. Le découpage en livraisons, avec leurs points d'arrêt, est dans 08.
2. **Ordre par couches** : préalables → portage Vue → fondations du back-end → authentification → utilisateurs et équipes → rôles et audit → paramètres → éléments transverses → mobile. Une tâche ne commence pas avant ses dépendances.
3. **Maquette d'abord** (D-042) : un écran ✚ de 03 est maquetté (tâches `TM-0n`) **avant** la tâche qui le construit (D-083).
4. **Rien sur une décision au statut *Proposé*** (07 règle 6). Le script de couverture liste ces décisions.
5. **Chaque mutation écrit son audit** dans sa transaction (D-061). Le test CA-20 vérifie que toute nouvelle route qui modifie est couverte.
6. **Chaque test porte un marqueur** `// couvre: FR-xxx, CA-yy` (D-081) : c'est ce qui relie un critère d'acceptation à son test.
7. **Définition de « terminé »** : D-003.

## 2. Vue d'ensemble

```text
Phase 0 Préalables ─▶ Phase 1 Portage Vue ─▶ Phase 2 Fondations back
                                                   │
          ┌────────────────────┬───────────────────┼────────────────────┐
          ▼                    ▼                   ▼                    ▼
   Phase 3 Auth ─▶ Phase 4 Utilisateurs/Équipes ─▶ Phase 5 Rôles/Audit  Phase 6 Paramètres
          │                    │                                         │
          └──────────┬─────────┴──────────────── Phase 7 Transverses ◀───┘
                     ▼
              Phase 8 Mobile (à partir de la phase 3 pour l'API d'authentification)
Maquette : TM-06 avant la phase 1 · TM-01 avant la phase 3 · TM-02 avant T3-05 · TM-03 avant T4-04 · TM-04 avant T4-09 · TM-05 avant la phase 8
```

## 3. Tâches

<!-- taches:debut -->

### Phase 0 — Préalables

| Id | Tâche | Modules | Couvre | Dépend de |
|---|---|---|---|---|
| T0-01 | **Vérifier l'étape G2** (dette de 07 §6) : Docker démarré, `migrate:fresh --seed`, `cargo test` | tous | NFR-10 | — |
| T0-02 | **Rapprochement avec la maquette** : 03 §9.3 et 04 §12 (inventaire de 47 lignes, actions groupées, jetons [à relever], noms des rôles et des types de champs) ; correction de 03, 04 et 05 (fait le 2026-12-19 : D-085 à D-092) | docs | — | pen.dev lisible |
| T0-03 | **Workspace Bun** à la racine (D-060) ; squelettes `@app/i18n`, `@app/tokens` (D-064) ; `apps/backend` passe de npm à Bun | racine, packages | NFR-07, NFR-10 | T0-01 |
| T0-04 | **Script de couverture** `scripts/couverture.ts` (D-082) ; à lancer avant chaque livraison | scripts | — | — |

### Maquette — écrans ✚ de 03 §9.1

| Id | Tâche | Couvre | Avant |
|---|---|---|---|
| TM-01 | Lot L1 Authentification, sombre et clair (**fait le 2026-12-19**) | S01, S02, S03, S04, S05, S06, E23 | phase 3 |
| TM-02 | Lot L2 Mon compte : fenêtres de la 2FA (S60 est le gabarit partagé de la fiche, D-087) (**fait le 2026-12-19**) | M61, M62 | T3-05 |
| TM-03 | Lot L3 Compléments admin (**fait le 2026-12-20**) | S09, S27, S43, M45, M70, M88, M89, E07, bandeau « désactivé » de E21 | T4-04 |
| TM-04 | Lot L4 Impersonation (**fait le 2026-12-20**) | M90, M91 | T4-09 |
| TM-05 | Lot L5 Mobile (**fait le 2026-12-23**) | MS01 à MS04, MS10, MS20, MS30, MS31, MS40, ME01 à ME03 | phase 8 |
| TM-06 | Lot L6 Vitrine et coque, sombre et clair (**fait le 2026-12-19**) : site vitrine, barre latérale de D-096 (Accueil, 5 places, ⋯), menu « Autres modules », exemple de module à onglets | S00, M07 | phase 1 |

### Phase 1 — Portage Vue (D-013, D-017)

| Id | Tâche | Modules | Couvre | Dépend de |
|---|---|---|---|---|
| T1-06 | **Routes en trois fichiers et zones** (D-095, D-097 ; **fait le 2026-12-24**) : `routes/{site,app,api}.rs` dans chaque module, `core::routing::modules`, groupes `invites`, `admin`, `protege` ; `/api/version` dans `core` ; `/` devient la vitrine S00, l'accueil connecté passe à `/app` ; redirection après connexion selon `admin.access` ; test d'architecture des trois fichiers. Les 57 tests existants restent verts | core, auth, users, blog | FR-107, S00 | T0-03, TM-06 |
| T1-01 | **Socle Vue** (**fait le 2026-12-24**) : `@inertiajs/vue3`, `resources/js/app.ts` (`resolve` sur `src/modules/*/ui/pages/**/*.vue`), coque `ShellLayout` (barre latérale de D-096 : Accueil, 5 places, ⋯ et M07 ; ordre lu dans `navigation.order` (D-100) ; topbar ; onglets de module ; menu utilisateur ; infobulles) et `SiteLayout` (04 §3.3), contrat `NavItem` + `navigation.rs` par module + prop partagée `navigation` filtrée par droits et modules actifs, thème `data-theme` posé depuis un cookie, `theme.css` de `@app/tokens` | core | FR-105, FR-108, M01, M04, M07, NFR-05, CA-25 | T1-06 |
| T1-02 | **Composants de base** (**fait le 2026-12-24**, dans `packages/ui`, D-107) (atomes et molécules de 04 §4) sur Reka UI ; test des contrastes calculés depuis `theme.css` (D-070) | core | NFR-03 | T1-01 |
| T1-03 | **Langues** (**fait le 2026-12-24**) : `vue-i18n`, chargement de `@app/i18n`, prop partagée `locale` ; conversion des messages serveur en clés (D-036) ; test « clés présentes dans fr et en » | core, auth, users, blog | NFR-04, CA-23 | T1-01 |
| T1-04 | **Portage des pages existantes** (**fait le 2026-12-24**) core, auth, users, blog (`@tiptap/vue-3` pour l'éditeur) ; mêmes fonctions qu'avant le portage | core, auth, users, blog | SEC-15 | T1-02, T1-03 |
| T1-07 | **Aucun élément statique** (D-105) : script `bun run statiques` (`scripts/statiques.ts`) qui parcourt les composants `.vue` et `.tsx` et refuse un tableau littéral passé à une liste, un menu ou des onglets (`options`, `items`, `tabs`…) ; listes lues dans les props partagées (`navigation`, référentiels) ; ajouté à `bun run check` | core | NFR-11, CA-30 | T1-01 |
| T1-05 | **Retrait de React** (**fait le 2026-12-24**) (`@inertiajs/react`, `@vitejs/plugin-react`, `@tiptap/react`) ; `vue-tsc --noEmit` dans `types:check` | backend | NFR-09 | T1-04 |
| T1-08 | **Écrans portés fidèles à la maquette** (**fait et vérifié le 2026-12-25**) : champs du board « Atoms · Formulaires », `PageHeader`, `TabsBar`, fil d'Ariane des sous-pages, listes en `TableCard` avec recherche, menu ⋯ (M20), `ConfirmDialog` (M43), `EmptyState`, `FileDropzone`, pagination numérotée (`PageOf.from/to/links`), toast ; connexion S01 en deux colonnes. Chaque composant construit quand un écran en a besoin, sans nouvelle fonction serveur (D-042) | core, auth, users, blog, `packages/ui` | S01, S20, S40, M20, M43 | T1-04 |

### Ordre retenu après T1-08 (D-109)

Le module utilisateurs est construit en premier, en quatre lots vérifiés l'un après l'autre. Chaque lot prend les morceaux des tâches ci-dessous dont il a besoin ; une tâche n'est cochée que lorsque toutes ses parties sont faites.

| Lot | Contenu | Morceaux de |
|---|---|---|
| U1 | Tables `users`, `roles`, `role_user`, `role_capability`, `api_tokens` au schéma de 05 §2 (statut, langue, fuseau, thème, téléphone, dernière connexion, e-mail unique sans casse, `is_system`, `scope`, `assigned_by`, appareil) ; refus de connexion selon le statut ; liste S20 (indicateurs, filtres rôle et statut, badges, dernière connexion) ; comptes de démonstration de la maquette. **Fait et vérifié le 2026-12-25** | T2-01, T4-02 |
| U2 | Fiche S21 (Profil en ligne, Rôles et grille D-111, Sessions, Activité), suspension M21, réactivation, désactivation côté serveur (son bouton arrive avec M29 en U3) ; prénom et nom séparés (D-110) ; suppression d'un compte retirée (D-052) ; `audit_logs` et listes de référence minimales (modules `audit` et `settings`). **Fait et vérifié le 2026-12-25** | T4-03, T2-03, T2-04 |
| U3a | Invitations S25 (inviter ou créer les comptes, D-113), S27 (renvoyer, révoquer), acceptation S05 et E23 ; e-mails mis en file (Mailpit D-115) ; réinitialisation M23 par lien (S04) ou mot de passe temporaire (E24) et changement obligatoire S07 (D-114) ; « Prévenir par email » de M21 ; mot de passe facultatif tant que l'invitation n'est pas acceptée ; expiration planifiée. Maquette L7 et e-mails validés le 2026-12-25 (D-112). **Codé le 2026-12-25, en attente de « vérifie U3a »** | T4-04, T3-02, T2-04 |
| U3b | Import CSV S26 et E22, actions groupées M29 (Attribuer un rôle, Suspendre, Désactiver ; Changer d'équipe avec U4) (D-112) | T4-05, T4-08 |
| U4 | Onglet Équipes : équipes, membres, responsable | T4-01 |

### Phase 2 — Fondations du back-end

| Id | Tâche | Modules | Couvre | Dépend de |
|---|---|---|---|---|
| T2-01 | **Évolution des tables existantes** (05 §2) en modifiant les migrations et en recréant la base (D-080) | auth | — | T1-05 |
| T2-02 | **Droits et portées** : catalogue fermé de 05 §4, renommages (D-076), colonne `scope`, trait `TeamDirectory` dans `core` (D-062), calcul des droits effectifs une fois par requête, aide de requête pour la portée, prop `authz` et composable `useCan()` | core, auth | FR-086, FR-106, SEC-04, NFR-02, CA-18, CA-22, CA-24 | T2-01 |
| T2-03 | **Module `audit`** (back) : table `audit_logs`, trait `AuditLog` dans `core`, codes par module (05 §5.1), masquage des secrets ; **harnais du test CA-20** | core, audit | CA-20 | T2-01 |
| T2-04 | **Queue et planificateur** (D-067) : driver `database`, jobs de base `SendMail`, `NotifyUser`, réessais, tâches `ExpireInvitations`, `LiftExpiredSuspensions`, `PruneExpiredSessions` (vides au départ) | core | NFR-08 | T2-01 |
| T2-05 | **Module `settings`** (back) : table `settings`, clés typées et valeurs par défaut (05 §3.6), trait `SettingsReader` | core, settings | — | T2-01 |
| T2-06 | **Contrôles d'architecture** : tableau des dépendances de 02 §4.2, test des pages `.vue` (D-022), format d'erreur JSON et catalogue ERR (05 §6), réponse 404 pour une ressource hors portée | bootstrap, core | NFR-06 | T2-02 |

### Phase 3 — Authentification et compte

| Id | Tâche | Modules | Couvre | Dépend de |
|---|---|---|---|---|
| T3-01 | **Connexion et déconnexion** : S01 (nouvelle maquette), statut du compte, limitation des tentatives (D-059), régénération de session, expiration après inactivité (D-058), confirmation de déconnexion | auth | FR-001, FR-002, M05, SEC-01, SEC-02, SEC-03, SEC-07 | TM-01, T2-06 |
| T3-02 | **Mot de passe oublié** : S03, S04, lien à usage unique de 60 min, réponse identique pour une adresse connue ou inconnue | auth | FR-003, SEC-09, CA-02 | T3-01, T2-04 |
| T3-03 | **2FA** : `totp-rs`, S02, M61, M62, codes de secours, S06 et middleware d'obligation (RG-17) | auth | FR-006, FR-007, FR-008, FR-009, CA-05, CA-06 | T3-01, T2-05 |
| T3-04 | **SSO web** Google et Microsoft (`laravel::auth::social`), refus sans compte ni invitation | auth | FR-004, SEC-10, CA-03 | T3-01 |
| T3-05 | **Mon compte** (D-087) : colonne `users.phone` et champ « Téléphone mobile » du profil (RG-26, D-106) ; S60 = composant de fiche utilisateur en mode « soi » (onglets Profil avec édition en ligne M28, mot de passe et accès 2FA M61, M62 ; Sessions ; Rôles en lecture), réutilisé par T4-03 côté admin ; thème dans M01 et langue FR/EN dans la topbar, enregistrés ; fuseau horaire (D-091) | auth, users | FR-006, FR-008, FR-010, FR-011, FR-012 | TM-02, T3-03 |

### Phase 4 — Utilisateurs et équipes

| Id | Tâche | Modules | Couvre | Dépend de |
|---|---|---|---|---|
| T4-01 | **Module `teams`** : tables, implémentation de `TeamDirectory`, S30 (grille et liste, choix mémorisé), S31, M30, M31, M32, M33 (responsable non retirable sans remplaçant, RG-24), M34 (saisie du nom), E30 | teams | FR-070, FR-071, FR-072, FR-073, FR-074, CA-15, CA-16 | T2-02, T2-03 |
| T4-02 | **Liste des utilisateurs** S20 : recherche, filtres (rôle, équipe, statut, sans 2FA E20), tri, pagination, portée, menu de ligne M20 | users | FR-050, FR-061, CA-14 | T4-01 |
| T4-03 | **Fiche utilisateur** S21, S28, S22, S23 : M28 (édition en ligne), M24, M25 (rôle hérité non retirable), M26, M27, droits effectifs avec leur origine, profils (`user_profiles` avec responsable hiérarchique, D-091), fermeture directe d'une session | users | FR-053, FR-054, FR-055, FR-057, FR-063, CA-12 | T4-02 |
| T4-04 | **Invitations** : S25 (numéro de téléphone facultatif, D-106), S27, acceptation S05 (E23), mail mis en file, expiration planifiée | users, auth | FR-005, FR-051, CA-04, CA-27 | TM-03, T4-02, T2-04 |
| T4-05 | **Import CSV** : S26, E22 (D-057) | users | FR-052, SEC-12, CA-11 | T4-04 |
| T4-06 | **Suspension, désactivation et réactivation** : M21, E21 (bandeau, réactivation directe), statut `deactivated` et table `deactivations` avec motif de départ (D-085), fin de suspension planifiée, garde-fous (RG-08, RG-09) | users, auth | FR-059, SEC-08, SEC-16, CA-01, CA-13 | T4-03 |
| T4-07 | **Lien de réinitialisation envoyé par un administrateur** : M23 | users | FR-058 | T3-02, T4-03 |
| T4-08 | **Actions groupées** : M29 (Attribuer un rôle, Changer d'équipe, Suspendre, Désactiver ; son propre compte exclu ; un audit par compte) | users | FR-060 | T4-06 |
| T4-09 | **Impersonation** mise aux règles de D-044 : M90, M91, interdiction sur un rôle super, audit de début et de fin | users | FR-062, SEC-13 | TM-04, T4-03 |

### Phase 5 — Rôles et audit

| Id | Tâche | Modules | Couvre | Dépend de |
|---|---|---|---|---|
| T5-01 | **Rôles** (module `rbac`, qui reprend l'administration des rôles de `users`) : S40, S41 (droits par module, portées, panneau « En clair » ; Administrateur non modifiable, D-089), M40, M41, M42 | rbac | FR-080, FR-081, FR-082, FR-083 | T2-02, T4-01 |
| T5-02 | **Suppression et comparaison** : M43 (refus si le rôle est attribué ; rôles système protégés, D-089), S42 (choix des deux rôles dans l'écran) | rbac | FR-084, FR-085, CA-17, CA-19 | T5-01 |
| T5-03 | **Demandes d'accès** : E05, M06, E06, S43, M45, notification aux détenteurs de `rbac.manage` | rbac, core | FR-087, FR-103 | TM-03, T5-01, T7-02 |
| T5-04 | **Écrans d'audit** : S50, S51, M50 (export CSV), onglet Activité S24 | audit, users | FR-056, FR-090, FR-091, FR-092, CA-21 | T2-03, T4-03 |

### Phase 6 — Paramètres

| Id | Tâche | Modules | Couvre | Dépend de |
|---|---|---|---|---|
| T6-01 | **Pages de paramètres** S70 (avec l'indicatif téléphonique par défaut, D-106), S71, S72 (avec M71, M72 pour le SSO), S73, S74 (avec l'ordre de la barre, D-100), S78 ; barre d'enregistrement E70, confirmation M70, erreur E03 | settings | FR-020, FR-021, FR-022, FR-023, FR-024, FR-025, FR-026, FR-109, CA-07, CA-28 | TM-03, T2-05 |
| T6-02 | **Référentiels** : S75, S76, M75, M76 (code verrouillé, désactivation plutôt que suppression), quatre listes dont Motifs de départ (D-086) | settings | FR-030, FR-031, FR-032, CA-08 | T6-01 |
| T6-03 | **Champs personnalisés** : M77, M78 (6 types et leurs options, Liste alimentée par un référentiel, « afficher dans le tableau », D-090), affichage dans les fiches, formulaires et tableaux selon les rôles | settings, users, teams | FR-033, FR-034, CA-09 | T6-02, T4-03 |
| T6-04 | **Intégrations** : S77, M80, M81, M82, M83, M89 ; trait `Channel`, SMTP réel, SMS, Teams et Slack simulés (`channel_outbox`) | integrations | FR-040, FR-041, FR-042, SEC-05 | T6-01, T2-04 |
| T6-05 | **Clés API** : M84, M85, M86, authentification par clé API sur `/api/v1` | integrations | FR-043, SEC-06, CA-10 | T6-04 |
| T6-06 | **Webhooks** : M87, M88, envois signés, historique des tentatives | integrations | FR-044, SEC-11 | T6-04 |

### Phase 7 — Éléments transverses

| Id | Tâche | Modules | Couvre | Dépend de |
|---|---|---|---|---|
| T7-01 | **Accueils** : S09 (zone app), S10 (tableau de bord admin, cartes cliquables) | core | FR-100 | TM-03, T4-02 |
| T7-02 | **Notifications** : module `notifications`, règles par événement (05 §3.8), panneau M02, envoi par canal | notifications | FR-101 | T6-04 |
| T7-03 | **Palette de commandes** M03 | core | FR-102 | T7-01 |
| T7-04 | **États communs** E01, E02, E04, E07 sur toutes les listes et fiches | core | FR-104 | T1-02 |
| T7-06 | **Widgets de l'accueil** (D-101, D-102) : contrat `Widget` + `widgets.rs` par module (core, users, rbac, audit), registre `core::widgets`, trois composants génériques (Indicateur, Liste, Barres), catalogue v1 des 8 widgets du tableau de bord actuel plus « Mes raccourcis » (D-103), clés `home.layout.admin` et `home.layout.app`, S79 (grille, catalogue, tailles, disposition par défaut, E70), S09 et S10 construits à partir de la disposition, une prop différée par widget avec états E01, E02, E04 | core, settings, users, rbac, audit | FR-110, S79, CA-29 | T7-01, T6-01 |
| T7-05 | **Finitions** : jeu de 10 000 utilisateurs et mesure de la liste, revue d'accessibilité, revue FR/EN et des deux thèmes | tous | NFR-01, NFR-03, CA-23, CA-25 | phases 3 à 6 |

### Phase 8 — Mobile (D-054, D-065, D-104)

| Id | Tâche | Modules | Couvre | Dépend de |
|---|---|---|---|---|
| T8-01 | **Création de l'app Expo** (SDK 58, *development build*), Uniwind figé, `@app/tokens`, i18next, **écran de démonstration** validé avant la suite | mobile | NFR-05 | T0-03 |
| T8-02 | **Authentification mobile** : API `/api/v1/auth/*` (connexion par numéro + mot de passe, D-106), jeton dans `expo-secure-store`, MS01, MS02, MS03, MS04, SSO par code à usage unique (D-066) | mobile, auth | FR-001, FR-003, FR-004, FR-007, FR-009, FR-013, SEC-14, CA-26, CA-31 | TM-05, T8-01, T3-04 |
| T8-03 | **Accueil mobile et onglets** : `GET me/home`, MS10 ; barre d'onglets lue dans `navigation` (D-105) | mobile, core | FR-111 | T8-02, T7-02 |
| T8-04 | **Notifications, profil, préférences, accès refusé** : MS20, MS30, MS31, MS40, ME01, ME02, ME03 | mobile | FR-002, FR-011, FR-012, FR-101, FR-103, FR-104 | T8-03, T7-02 |
| T8-05 | **Retrait du module `blog`** (D-098) à la clôture : code, pages, migrations (base recréée tant qu'il n'y a pas de données réelles, D-080), droits `blog.*`, données de démonstration, entrée de menu ; `@tiptap/vue-3` retiré s'il n'a plus d'usage ; tous les tests verts sans lui | blog, core | — | T8-04 |

<!-- taches:fin -->

## 4. Tests attendus par tâche

Chaque tâche livre ses tests dans `tests/<module>/main.rs` (D-027), marqués `// couvre: …` (D-081) :

| Type | Règle |
|---|---|
| Critère d'acceptation | au moins un test par CA cité dans la colonne « Couvre » |
| Droits | pour chaque route : un appel autorisé, un appel sans droit (403), un appel hors portée (404) |
| Audit | toute nouvelle route qui modifie est ajoutée au harnais CA-20 de T2-03 |
| Erreurs | chaque ERR-nnn levé par la tâche a un test qui vérifie sa clé et son statut HTTP |
| Contrats | nouvelles props et réponses dans `contracts.rs` ; le test de fraîcheur reste vert |
| Langues | toute nouvelle clé dans `fr.json` et `en.json` ; le test i18n reste vert |
| Mobile | `tsc --noEmit` ; les tests d'écran (jest-expo) ne sont écrits que pour MS01 et MS02 en v1 |

## 5. Contrôle de couverture

`bun scripts/couverture.ts` (sortie ≠ 0 en cas d'erreur) :

1. chaque FR, SEC, NFR, CA défini dans 01 apparaît dans au moins une tâche du §3 ;
2. chaque S, M, E, MS, ME défini dans 03 apparaît dans au moins une tâche ;
3. aucun identifiant cité dans les tâches n'est inconnu de 01 ou de 03 ;
4. chaque D-xxx cité dans `docs/` existe dans 07, et chaque RG-xx dans 00 ;
5. il signale les décisions encore au statut *Proposé* ;
6. il signale les CA sans test marqué `couvre: CA-xx` (avertissement ; erreur avec `--strict`, exigé à partir de la livraison finale, voir 08).

Les plages (« FR-020 à FR-026 », « M80 à M83 ») sont développées, et les identifiants sont comparés **comme mots entiers**.

## 6. Risques de réalisation

| Risque | Tâche concernée | Parade |
|---|---|---|
| Le portage Vue prend plus de temps que prévu | T1-04 | Porter les pages telles quelles, sans les reconcevoir ; les nouveaux écrans viennent après |
| Uniwind ne fonctionne pas avec le SDK 58 | T8-01 | Écran de démonstration avant toute autre tâche mobile ; repli possible sur NativeWind (Tailwind 4) en le notant dans 07 |
| Calcul des droits trop coûteux | T2-02 | Mesure dès T2-02 (requêtes SQL par requête HTTP) ; NFR-01 revérifié en T7-05 |
| La maquette reste illisible par l'outil | T0-02, TM-0n | Rapprochement fait à l'œil par le porteur, avec captures ; les TM peuvent être dessinés par le porteur |
| Index partiel non pris en charge par le constructeur de schéma | T4-04 | Requête SQL brute dans la migration (05 §3.2) |

## 7. Décisions introduites par ce document

D-081 à D-083, validées le 2026-12-19 :

| Id | Objet |
|---|---|
| D-081 | Chaque test porte un marqueur `// couvre: FR-xxx, CA-yy` ; c'est ce que lit le script de couverture |
| D-082 | Le script de couverture est en TypeScript, lancé avec Bun : `scripts/couverture.ts` |
| D-083 | Les écrans ✚ sont maquettés lot par lot, juste avant la phase qui les construit (TM-01 à TM-05), pas tous d'avance |
