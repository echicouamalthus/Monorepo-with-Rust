# 01 — PRD · Nitro (socle d'administration)

| Champ | Valeur |
|---|---|
| Version | 0.7 |
| Date | 2026-12-19 |
| Statut | **Validé** par le porteur le 2026-12-19 · v0.3 : alignement sur la maquette (D-085 à D-092) · v0.4 : FR-107 et FR-108 (D-096, D-097) · v0.5 : FR-109 et CA-28 (D-099) · v0.6 : FR-109 réécrite, FR-110, CA-28 réécrit, CA-29 (D-100, D-101) · v0.7 : mobile sans annuaire, FR-111, NFR-11, CA-30 (D-104, D-105) · v0.8 : connexion mobile par téléphone, CA-31 (D-106) |
| Dépend de | 00 (glossaire, règles RG), 07 (décisions D) |
| Préséance | Le registre 07 fait foi (D-001). Les termes sont définis dans 00 §2 et ne sont pas redéfinis ici. |

Identifiants : **FR-nnn** exigence fonctionnelle · **SEC-nn** sécurité · **NFR-nn** non fonctionnelle · **CA-nn** critère d'acceptation. Les numéros d'écran **Sxx** seront attribués dans 03 ; ici, les écrans sont désignés par leur nom dans la maquette.

Priorités (MoSCoW) : **M** indispensable en v1 · **S** souhaité en v1 · **C** si le temps le permet · **W** pas en v1.
Canal : **W** web (Vue + Inertia) · **Mo** mobile (React Native, Expo) · **A** API.

---

## 1. Contexte et vision

Le monorepo a déjà les fondations d'un back-end modulaire : identité, rôles en base, utilisateurs, un module blog et des contrats typés (étapes C à G2). La maquette `Maquette.pen` décrit la suite : un **socle d'administration paramétrable sans code**.

> **Vision** — Une organisation installe Nitro et, sans écrire de code, règle son identité visuelle, sa sécurité, ses utilisateurs, ses équipes, ses rôles et ses droits. Chaque changement est tracé. Chaque futur module métier hérite de ce socle au lieu de le refaire.

## 2. Objectifs et indicateurs

| Objectif | Indicateur | Cible v1 |
|---|---|---|
| O1 — Administrer sans développeur | Part des écrans de la maquette réalisés et reliés | 100 % des actions de l'inventaire (D-042) |
| O2 — Droits fins et lisibles | Un admin peut expliquer pourquoi un utilisateur a un droit | Chaque droit effectif affiche son origine : rôle direct ou équipe (FR-063) |
| O3 — Traçabilité complète | Mutations sans entrée d'audit | 0, contrôlé par test (CA-20) |
| O4 — Socle réutilisable | Un nouveau module déclare ses droits et apparaît dans l'éditeur de rôles sans modifier le socle | Vérifié avec le module blog (CA-24) |
| O5 — Deux thèmes, deux langues | Écrans disponibles en sombre/clair et FR/EN | 100 % |

## 3. Utilisateurs

Les acteurs sont décrits dans 00 §3 : super-administrateur, administrateur, responsable d'équipe, utilisateur, système, service externe.

## 4. Périmètre

Voir 00 §1. Le mobile v1 est fixé par D-054.

---

## 5. Exigences fonctionnelles

### 5.1 Authentification et compte (module `auth`)

| Id | Exigence | Prio | Canal | Fondement |
|---|---|---|---|---|
| FR-001 | Se connecter avec un mot de passe : par e-mail sur le web, par numéro de téléphone sur le mobile. | M | W, Mo | RG-03, RG-26, D-106 |
| FR-002 | Se déconnecter (avec confirmation dans le menu utilisateur). | M | W, Mo | maquette Interactions · Déconnexion |
| FR-003 | Demander un lien de réinitialisation du mot de passe, puis définir un nouveau mot de passe. Sur le mobile, on saisit son numéro et le lien part vers l'e-mail du compte (pas de SMS en v1). | M | W, Mo | SEC-09, D-106 |
| FR-004 | Se connecter avec Google ou Microsoft, si le fournisseur est activé dans les paramètres. Seuls les comptes existants ou invités sont acceptés. | M | W, Mo | D-033 |
| FR-005 | Accepter une invitation : ouvrir le lien, définir son mot de passe (ou lier son compte SSO), arriver connecté. | M | W | RG-15 |
| FR-006 | Activer la 2FA par application TOTP : QR code, code de vérification, puis affichage unique de 10 codes de secours. | M | W | D-034, D-053 |
| FR-007 | Saisir un code TOTP ou un code de secours à la connexion quand la 2FA est active. | M | W, Mo | D-034 |
| FR-008 | Désactiver sa 2FA (mot de passe exigé) ou régénérer ses codes de secours. Impossible si la 2FA est obligatoire. | M | W | RG-17 |
| FR-009 | Être forcé à activer la 2FA avant d'accéder au reste quand elle est obligatoire (réglage global ou rôle, D-117). | M | W, Mo | RG-17 |
| FR-010 | Consulter et fermer ses propres sessions actives. | S | W | — |
| FR-011 | Modifier son profil (nom, téléphone sur le web seulement, poste, site, champs personnalisés autorisés) et son mot de passe. | M | W, Mo | RG-13, RG-26 |
| FR-012 | Choisir son thème (sombre/clair, dans le menu de l'avatar) et sa langue (FR/EN, dans la barre du haut). Le choix est conservé sur tous ses appareils. | M | W, Mo | RG-21, D-035, D-037, D-087 |
| FR-013 | Obtenir un jeton d'accès mobile à la connexion et le révoquer à la déconnexion. | M | Mo, A | D-016 |

### 5.2 Paramètres (module `settings`)

| Id | Exigence | Prio | Canal | Fondement |
|---|---|---|---|---|
| FR-020 | **Général** : nom de l'organisation, logo, fuseau horaire, format de date, langue par défaut. | M | W | RG-01 |
| FR-021 | **Apparence** : thème par défaut des nouveaux comptes, aperçu en direct. | M | W | RG-21 |
| FR-022 | **Authentification** : politique de mot de passe, 2FA obligatoire ou non, fournisseurs SSO activés, durée de validité des invitations, durée d'inactivité d'une session. | M | W | D-050, D-055, D-058 |
| FR-023 | **Notifications** : pour chaque événement, choisir les destinataires et les canaux (application, e-mail, SMS, Teams, Slack selon les intégrations configurées). | S | W | D-043 |
| FR-024 | **Modules** : activer ou désactiver un module métier. Les modules du socle sont affichés comme non désactivables. | S | W | RG-20, D-051 |
| FR-025 | Une **barre d'enregistrement** apparaît dès qu'un champ change (Enregistrer / Annuler). Quitter la page avec des modifications non enregistrées demande confirmation. | M | W | maquette Save Bar |
| FR-026 | Une erreur d'enregistrement affiche l'état « Erreur d'enregistrement » sans perdre la saisie. | M | W | maquette États |

### 5.3 Référentiels et champs personnalisés (module `settings`)

| Id | Exigence | Prio | Canal | Fondement |
|---|---|---|---|---|
| FR-030 | Voir les listes de référence (Postes, Sites, Motifs de suspension, Motifs de départ), avec leur nombre de valeurs et « Utilisé par ». | M | W | D-038, D-086 |
| FR-031 | Ajouter, modifier, réordonner, activer ou désactiver une valeur. Supprimer seulement une valeur jamais utilisée. | M | W | RG-12 |
| FR-032 | Le code d'une valeur utilisée n'est plus modifiable. | M | W | RG-12 |
| FR-033 | Créer, modifier, activer ou désactiver un champ personnalisé sur Utilisateur ou Équipe : 6 types (Texte, Nombre, Date, Liste, Oui/Non, Fichier) et leurs options, obligatoire ou non, affiché ou non dans le tableau, rôles autorisés à le voir. | M | W | D-039, D-090, RG-13 |
| FR-034 | Les champs personnalisés actifs apparaissent dans les formulaires et fiches concernés, selon les rôles. | M | W, Mo | RG-13 |

### 5.4 Intégrations (module `settings`)

| Id | Exigence | Prio | Canal | Fondement |
|---|---|---|---|---|
| FR-040 | Configurer le SMTP et envoyer un e-mail de test. | M | W | D-043 |
| FR-041 | Configurer un fournisseur SMS (simulé en v1) et envoyer un SMS de test. | S | W | D-043 |
| FR-042 | Connecter Microsoft Teams (URL de webhook entrant) et Slack (simulé en v1), avec un message de test. | C | W | D-043 |
| FR-043 | Créer une clé API (nom, droits accordés), afficher son secret une seule fois, la révoquer. | S | W, A | RG-16 |
| FR-044 | Ajouter, modifier, désactiver, supprimer un webhook (URL, événements). Envoyer un appel de test. | S | W | D-024, D-026 |

### 5.5 Utilisateurs (module `users`)

| Id | Exigence | Prio | Canal | Fondement |
|---|---|---|---|---|
| FR-050 | Lister les utilisateurs avec recherche, tri, pagination et filtres (rôle, équipe, statut, « Sans 2FA »). | M | W | maquette Users · Liste |
| FR-051 | Inviter une ou plusieurs adresses (numéro de téléphone facultatif pour chacune) en proposant rôles et équipes. Renvoyer ou révoquer une invitation en attente. | M | W | RG-02, RG-15 |
| FR-052 | Importer des utilisateurs par fichier CSV, avec un compte rendu (lignes créées, lignes rejetées et motif). | S | W | D-057 |
| FR-053 | Fiche utilisateur, onglet **Profil** : informations, téléphone, poste, site, responsable hiérarchique, langue, fuseau horaire, identifiant interne, champs personnalisés ; modification en ligne par un admin. | M | W | RG-13, RG-25, D-091 |
| FR-054 | Fiche, onglet **Équipes** : équipes de l'utilisateur, ajouter à une équipe, retirer d'une équipe. | M | W | — |
| FR-055 | Fiche, onglet **Sessions** : sessions actives et jetons, tout déconnecter. | S | W | — |
| FR-056 | Fiche, onglet **Activité** : entrées d'audit dont l'utilisateur est l'acteur ou la cible. | S | W | RG-18 |
| FR-057 | Ajouter un rôle direct à un utilisateur ou le lui retirer. Un rôle hérité est affiché avec son équipe d'origine et n'est pas retirable. | M | W | RG-07 |
| FR-058 | Envoyer à un utilisateur un lien de réinitialisation de mot de passe. | M | W | SEC-09 |
| FR-059 | Suspendre (motif obligatoire, date de fin facultative) et réactiver un compte. L'état « Compte suspendu » ou « Compte désactivé » est visible sur la fiche ; la réactivation est directe. | M | W | RG-03, RG-14, RG-08, RG-09, D-085 |
| FR-060 | Actions groupées sur une sélection : attribuer un rôle, changer d'équipe, suspendre, **désactiver** (motif de départ ; son propre compte exclu). Pas de suppression définitive. | S | W | D-052, D-085 |
| FR-061 | Menu d'actions sur chaque ligne de la liste. | M | W | maquette menu de ligne |
| FR-062 | Naviguer « en tant que » un utilisateur (impersonation), avec un bandeau permanent et un bouton de retour. Interdit sur un rôle super, tracé dans l'audit. | S | W | D-044 |
| FR-063 | Afficher les **droits effectifs** d'un utilisateur, avec l'origine de chacun (rôle, équipe). | M | W | RG-05, O2 |

### 5.6 Équipes (module `teams`)

| Id | Exigence | Prio | Canal | Fondement |
|---|---|---|---|---|
| FR-070 | Lister les équipes en vue grille ou liste. | M | W | maquette Équipes |
| FR-071 | Créer et modifier une équipe : nom, description, rôle par défaut, champs personnalisés. | M | W | D-040 |
| FR-072 | Page détail d'une équipe : membres, rôle par défaut, responsable. | M | W | — |
| FR-073 | Ajouter des membres (recherche, sélection multiple) et retirer un membre. Le responsable ne se retire qu'après avoir désigné un remplaçant. | M | W | RG-07, RG-24 |
| FR-074 | Supprimer une équipe en saisissant son nom en majuscules. | M | W | RG-11, D-041 |

### 5.7 Rôles et droits (module `rbac`)

| Id | Exigence | Prio | Canal | Fondement |
|---|---|---|---|---|
| FR-080 | Lister les rôles avec leur nombre d'utilisateurs et un filtre. | M | W | maquette Roles · Liste |
| FR-081 | Créer un rôle vide, dupliquer un rôle, ou copier les droits d'un rôle existant. | M | W | — |
| FR-082 | Éditer un rôle : pour chaque module, cocher les droits et choisir leur portée (propres, équipe, tout). | M | W | D-032, RG-04 |
| FR-083 | Panneau « **En clair** » : résumé en phrases de ce que le rôle permet. | S | W | maquette Éditeur |
| FR-084 | Comparer deux rôles côte à côte, différences mises en évidence. | S | W | maquette Comparaison |
| FR-085 | Supprimer un rôle non attribué, après confirmation. Les rôles système (Administrateur, Lecteur) ne se suppriment pas. | M | W | RG-10, D-049, D-089 |
| FR-086 | Les droits proposés dans l'éditeur sont exactement ceux déclarés par les modules installés. | M | W | RG-04, O4 |
| FR-087 | Recevoir et traiter les demandes d'accès : accorder en attribuant un rôle, ou refuser. | S | W | D-045 |

### 5.8 Audit (module `audit`)

| Id | Exigence | Prio | Canal | Fondement |
|---|---|---|---|---|
| FR-090 | Consulter le journal : filtres par période, acteur, code, cible. | M | W | RG-18 |
| FR-091 | Voir le détail d'une entrée : état avant et après, adresse IP, appareil. | M | W | maquette Audit détail |
| FR-092 | Exporter le résultat filtré en CSV. | S | W | D-056 |

### 5.9 Transverses (module `core`)

| Id | Exigence | Prio | Canal | Fondement |
|---|---|---|---|---|
| FR-100 | Tableau de bord d'accueil de la zone admin (indicateurs du socle, activité récente). | M | W | D-046 |
| FR-101 | Panneau de notifications : liste, marquer comme lu, lien vers l'objet concerné. | S | W, Mo | — |
| FR-102 | Palette de commandes (raccourci clavier) : aller à un écran, chercher un utilisateur. | C | W | maquette Command Palette |
| FR-103 | Écran 403 avec demande d'accès (message facultatif) et confirmation « Demande envoyée ». | M | W, Mo | RG-19, D-045 |
| FR-104 | États communs sur chaque liste : vide, chargement, erreur. | M | W, Mo | maquette États |
| FR-105 | Infobulle sur chaque icône sans libellé. | M | W | D-042 |
| FR-106 | Menus et actions masqués quand l'utilisateur n'a pas le droit. Le serveur refuse quand même (SEC-04). | M | W, Mo | RG-19 |
| FR-107 | **Site vitrine public** sur `/` : présentation de l'organisation et bouton « Se connecter » ; un utilisateur connecté y voit « Accéder à mon espace ». Après connexion : `/admin` avec `admin.access`, sinon `/app`. | M | W | D-097 |
| FR-108 | **Barre latérale** : Accueil, puis les 5 modules les plus récents visibles par l'utilisateur, puis ⋯ qui ouvre « Autres modules » avec les plus anciens ; les sous-pages d'un module sont des onglets dans son en-tête. | M | W | D-094, D-096, RG-20 |
| FR-109 | **Ordre de la barre latérale** : dans Paramètres › Modules, l'administrateur réordonne les modules (glisser-déposer ou ↑ ↓) ; les 5 premiers modules actifs forment la barre, les suivants passent sous ⋯ ; l'ordre s'applique à tous, filtré par les droits de chacun, et peut revenir à l'ordre par défaut. | S | W | D-100 |
| FR-110 | **Widgets de l'accueil** : dans Paramètres › Accueil, l'administrateur compose l'accueil admin et l'accueil membre à partir des widgets déclarés par les modules (ajouter, déplacer, taille 1, 2 ou 4 colonnes, retirer, disposition par défaut) ; chaque utilisateur ne voit que les widgets des modules actifs dont il a le droit. | S | W | D-101 |
| FR-111 | **Accueil mobile personnel** : après la connexion, l'app ouvre un accueil qui montre les notifications non lues et l'état de sécurité du compte (2FA, dernière connexion), avec accès à Notifications et à Moi. | M | Mo | D-104 |

### 5.10 Mobile (application Expo)

Le périmètre exact est fixé par D-054, modifiée par D-104 : FR-001 à FR-004, FR-007, FR-009, FR-011 à FR-013, FR-034, FR-101, FR-103, FR-104, FR-106, FR-111. Le mobile est l'espace personnel de l'utilisateur : aucun élément de gestionnaire (annuaire des utilisateurs et des équipes compris). Toute l'administration (paramètres, rôles, audit, actions sur les comptes) reste sur le web en v1.

---

## 6. Exigences de sécurité

| Id | Exigence | Fondement |
|---|---|---|
| SEC-01 | Mots de passe stockés avec le hachage par défaut de Laravel Rust ; politique minimale de 12 caractères, réglable. | D-055 |
| SEC-02 | Protection CSRF sur toutes les requêtes web qui modifient (déjà active via Inertia et le cookie XSRF). | — |
| SEC-03 | Limitation des tentatives : connexion, code 2FA, mot de passe oublié. | D-059 |
| SEC-04 | **Chaque route qui lit ou modifie vérifie le droit et la portée côté serveur.** Le masquage dans l'interface n'est qu'un confort (FR-106). | RG-19, D-024 |
| SEC-05 | Secrets d'intégration, de webhook et de 2FA chiffrés avec la clé de l'application. | RG-23 |
| SEC-06 | Jetons d'accès, clés API, jetons d'invitation et codes de secours conservés sous forme d'empreinte. | RG-16, RG-23 |
| SEC-07 | Session régénérée à la connexion ; cookies `HttpOnly`, `SameSite=Lax`, `Secure` hors local ; expiration après inactivité. | D-058 |
| SEC-08 | Suspension = sessions fermées et jetons révoqués dans la même transaction. | RG-03 |
| SEC-09 | « Mot de passe oublié » répond toujours la même chose, que l'adresse existe ou non. Lien à usage unique, valable 60 minutes. | — |
| SEC-10 | SSO : vérification du paramètre `state` (fournie par le module natif). Pas de création de compte à la première connexion SSO. | D-033 |
| SEC-11 | Appels de webhook signés (HMAC-SHA256 avec le secret du webhook, en-tête de signature et horodatage). | — |
| SEC-12 | Import : type et taille du fichier contrôlés, chaque ligne validée comme un formulaire. | D-057 |
| SEC-13 | Impersonation : interdite sur un rôle super, non imbriquable, bandeau toujours visible, début et fin tracés. | D-044 |
| SEC-14 | Mobile : le jeton est stocké dans `expo-secure-store`, jamais dans un stockage en clair. | D-016 |
| SEC-15 | Le contenu HTML saisi (blog) reste nettoyé côté serveur (`ammonia`). | ARCHITECTURE.md D5 |
| SEC-16 | Garde-fous d'administration : il reste toujours un super-administrateur actif, et personne ne peut s'auto-suspendre ni retirer ses propres droits d'administration. | RG-08, RG-09, D-048 |

## 7. Exigences non fonctionnelles

| Id | Exigence |
|---|---|
| NFR-01 | Une liste paginée (50 lignes) répond en moins de 500 ms côté serveur avec 10 000 utilisateurs en base (mesure locale). |
| NFR-02 | Calcul des droits effectifs fait une seule fois par requête, sans requête SQL par droit vérifié. |
| NFR-03 | Accessibilité : contrastes WCAG 2.1 AA dans les deux thèmes, navigation complète au clavier sur le web, libellés accessibles sur les icônes. |
| NFR-04 | Internationalisation : aucun texte en dur dans les composants ; le serveur renvoie des clés de traduction (D-036) ; FR et EN complets. |
| NFR-05 | Navigateurs : deux dernières versions de Chrome, Edge et Firefox. Mobile : Android 10 ou plus récent. |
| NFR-06 | Chaque FR « M » a au moins un test automatisé côté serveur. Les tests d'architecture (D-020) et de fraîcheur des contrats (D-025) restent verts. |
| NFR-07 | Les types échangés entre le back et les deux fronts viennent uniquement de `packages/contracts`. Aucun type de props n'est écrit à la main. |
| NFR-08 | Une action d'administration ne bloque jamais sur un service externe : mails, SMS et webhooks passent par la queue (D-026). |
| NFR-09 | Le code compile sans avertissement nouveau ; `cargo test` et la vérification de types des deux fronts passent avant chaque livraison (D-003). |
| NFR-10 | Installation locale reproductible en suivant `SETUP.md` (Docker Postgres 5433, Bun, Expo). |
| NFR-11 | **Aucun élément statique** (D-105) : aucune liste d'options, d'entrées de menu ou d'onglets n'est écrite dans un composant web ou mobile ; elles viennent des props Inertia ou de l'API, filtrées par droits. |

## 8. Critères d'acceptation

| Id | Critère | Couvre |
|---|---|---|
| CA-01 | Un utilisateur suspendu ou désactivé qui tente de se connecter est refusé ; ses sessions et jetons antérieurs ne fonctionnent plus. | FR-001, FR-059, SEC-08 |
| CA-02 | Une adresse inconnue au « mot de passe oublié » reçoit la même réponse qu'une adresse connue, et aucun mail n'est envoyé. | FR-003, SEC-09 |
| CA-03 | Une première connexion Google avec une adresse qui n'est ni un compte ni une invitation est refusée. | FR-004, SEC-10 |
| CA-04 | Une invitation expirée affiche un message clair et ne crée pas de compte ; l'admin peut la renvoyer. | FR-005, FR-051 |
| CA-05 | Avec la 2FA obligatoire, un utilisateur sans 2FA ne peut ouvrir aucun écran autre que l'activation de la 2FA et la déconnexion. | FR-009 |
| CA-06 | Un code de secours n'est accepté qu'une fois. | FR-007 |
| CA-07 | Modifier un paramètre puis quitter la page sans enregistrer demande confirmation ; « Annuler » rétablit les valeurs. | FR-025 |
| CA-08 | Une valeur de référentiel utilisée ne propose pas « Supprimer » et son code est grisé ; désactivée, elle n'est plus proposée dans les formulaires mais reste affichée sur les fiches existantes. | FR-031, FR-032 |
| CA-09 | Un champ personnalisé réservé au rôle Comptable n'apparaît pas, et n'est pas renvoyé par le serveur, pour un utilisateur sans ce rôle. | FR-033, FR-034 |
| CA-10 | Le secret d'une clé API n'est plus jamais affiché après la fermeture de la modale « Clé créée ». | FR-043 |
| CA-11 | Un import de 10 lignes dont 2 invalides crée 8 invitations et liste les 2 rejets avec leur motif. | FR-052 |
| CA-12 | Le rôle hérité d'une équipe apparaît sur la fiche avec le nom de l'équipe, sans bouton « Retirer ». | FR-057, RG-07 |
| CA-13 | Le dernier super-administrateur actif ne peut être ni suspendu ni privé de son rôle super ; un administrateur ne peut pas se suspendre lui-même. | FR-059, SEC-16 |
| CA-14 | Avec `users.update` en portée `équipe`, un responsable peut modifier un membre de son équipe et reçoit un 404 sur un utilisateur hors de ses équipes (la fiche est traitée comme inexistante, D-123). | FR-053, FR-082, RG-06 |
| CA-15 | Sortir un utilisateur d'une équipe lui retire immédiatement les droits hérités de cette équipe. | FR-073, RG-05 |
| CA-16 | La suppression d'une équipe ne s'active qu'après saisie exacte de son nom en majuscules. | FR-074 |
| CA-17 | La suppression d'un rôle attribué est refusée avec un message qui indique combien d'utilisateurs et d'équipes l'utilisent. | FR-085 |
| CA-18 | Un nouveau droit déclaré dans le code d'un module apparaît dans l'éditeur de rôles après redémarrage, sans migration. | FR-086 |
| CA-19 | La comparaison de deux rôles met en évidence chaque droit présent dans un seul des deux, ou avec des portées différentes. | FR-084 |
| CA-20 | Un test parcourt toutes les routes qui modifient et vérifie qu'un appel réussi écrit exactement une entrée d'audit avec un code de la liste fermée. | FR-090, RG-18 |
| CA-21 | L'export CSV du journal contient les mêmes lignes que l'écran filtré. | FR-092 |
| CA-22 | Une route appelée sans le droit requis renvoie 403 (web : écran 403 avec demande d'accès ; API : JSON avec clé d'erreur), même si le bouton a été masqué. | FR-103, FR-106, SEC-04 |
| CA-23 | En passant de FR à EN, aucun texte français ne reste à l'écran, y compris les messages de validation. | FR-012, NFR-04 |
| CA-24 | Le module blog déclare ses droits et apparaît dans l'éditeur de rôles sans modification du socle. | O4, FR-086 |
| CA-25 | Chaque écran web s'affiche correctement en thème sombre et en thème clair. | FR-012, D-037 |
| CA-26 | Sur le mobile, après fermeture et réouverture de l'app, l'utilisateur est toujours connecté ; après déconnexion, le jeton est révoqué côté serveur. | FR-013, SEC-14 |
| CA-27 | Couper le serveur SMTP n'empêche pas d'inviter : l'invitation est créée, le mail est réessayé par la queue. | FR-051, NFR-08 |
| CA-28 | Après avoir placé un module en 2ᵉ position dans Paramètres › Modules et enregistré, tous les utilisateurs qui y ont droit le voient en 2ᵉ place de la barre ; un utilisateur sans ce droit voit le module suivant à sa place ; le réordonnancement marche aussi au clavier (↑ ↓). | FR-109, D-100 |
| CA-29 | Un widget ajouté à l'accueil admin dans Paramètres › Accueil apparaît pour les administrateurs qui ont son droit et n'apparaît pas pour les autres ; désactiver son module le retire de l'accueil sans erreur ; un widget dont la source échoue affiche son état d'erreur sans bloquer les autres. | FR-110, D-101 |
| CA-30 | `bun run statiques` échoue dès qu'un composant Vue ou mobile contient une liste d'options, d'entrées de menu ou d'onglets écrite en dur ; sur le code livré il passe, et retirer un droit à un utilisateur retire l'entrée correspondante de ses menus sans changer le front. | NFR-11, D-105 |
| CA-31 | Sur le mobile, un numéro inconnu, un compte sans numéro et un mauvais mot de passe reçoivent tous la même réponse « Numéro ou mot de passe incorrect » ; « 07 08 09 10 11 » saisi avec l'indicatif +225 retrouve le compte `+2250708091011` ; enregistrer un numéro déjà pris par un autre compte est refusé (ERR-039). | FR-001, RG-26, D-106 |

## 9. Hors périmètre v1

Voir 00 §1 et 07 §5. S'y ajoutent l'administration depuis le mobile (D-054) et la suppression définitive de compte (D-052).

## 10. Hypothèses, dépendances, risques

| Type | Sujet | Conséquence / parade |
|---|---|---|
| Dépendance | Portage React → Vue (D-017) avant les nouveaux écrans | Il retarde la première livraison visible ; il est découpé par module dans 08. |
| Dépendance | Queue (D-026) avant les invitations | La queue fait partie de la première livraison du socle. |
| Risque | Laravel Rust 0.2 est jeune : 2FA, locale et certaines fonctions sont absentes | Construire dans nos modules (D-034, D-036) et vérifier chaque fonction dans la doc locale avant de l'utiliser. |
| Risque | Uniwind est récent ; compatibilité avec la version d'Expo | La version exacte est figée dans 02 et vérifiée par un écran de démonstration avant le reste du mobile. |
| Risque | Calcul des portées (`équipe`) coûteux dans les listes | Filtrage par requête SQL (jointure sur les équipes) plutôt qu'en mémoire (NFR-02) ; détail dans 02 et 05. |
| Hypothèse | Une seule organisation (D-030) | Pas de colonne d'organisation dans les tables en v1. |

## 11. Traçabilité

| Règle (00) | Exigences |
|---|---|
| RG-02 | FR-051, FR-052 |
| RG-03 | FR-001, FR-059, SEC-08 |
| RG-04 | FR-082, FR-086 |
| RG-05 | FR-063, CA-15 |
| RG-06 | CA-14 |
| RG-07 | FR-057, FR-073, CA-12 |
| RG-08, RG-09 | FR-059, SEC-16, CA-13 |
| RG-10 | FR-085, CA-17 |
| RG-11 | FR-074, CA-16 |
| RG-12 | FR-031, FR-032, CA-08 |
| RG-13 | FR-033, FR-034, CA-09 |
| RG-14 | FR-059 |
| RG-15 | FR-005, FR-051, CA-04 |
| RG-16 | FR-043, CA-10 |
| RG-17 | FR-008, FR-009, CA-05 |
| RG-18 | FR-056, FR-090, CA-20 |
| RG-19 | FR-103, FR-106, SEC-04, CA-22 |
| RG-20 | FR-024 |
| RG-21 | FR-012, FR-021 |
| RG-22 | FR-105 |
| RG-23 | SEC-05, SEC-06 |
| RG-24 | FR-073 |
| RG-25 | FR-053 |
| RG-26 | FR-001, FR-011, FR-051, FR-053 |
| RG-01 | FR-020 |

La traçabilité complète FR → écran Sxx → tâche Tn-nn → test sera dans 06, contrôlée par script (D-004).
