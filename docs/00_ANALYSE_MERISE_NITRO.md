# 00 — Analyse MERISE · Nitro (socle d'administration)

| Champ | Valeur |
|---|---|
| Version | 0.4 |
| Date | 2026-12-19 |
| Statut | **Validé** par le porteur le 2026-12-19 · v0.3 : alignement sur la maquette (D-085 à D-092) · v0.4 : numéro de téléphone (D-106, RG-26) |
| Sources | `Maquette.pen` (pages 05 à 09, inventaire « Actions et destinations »), `ARCHITECTURE.md`, `SETUP.md`, code de `apps/backend` (étapes C à G2) |
| Préséance | En cas de contradiction, le **registre des décisions (07)** fait foi (D-001). Ce document est le **seul glossaire** du dossier : les autres documents y renvoient sans redéfinir les termes. |

Chaque règle renvoie à la décision de 07 qui la fonde.

---

## 1. Objet et périmètre

Nitro est un **socle d'administration paramétrable sans code** : une organisation y règle ses paramètres, gère ses utilisateurs, ses équipes, ses rôles et ses droits, et consulte un journal d'audit. Les futurs modules métier (le blog existant, d'autres) se branchent dessus et en héritent : identité, droits, audit, référentiels.

| Dans le périmètre (v1) | Hors périmètre (v1) |
|---|---|
| Paramètres : Général, Apparence, Authentification, Notifications, Modules, Référentiels, Intégrations | Plusieurs organisations (multi-tenant) — D-030 |
| Utilisateurs : liste, fiche (profil, équipes, sessions, activité), invitation, import, suspension | Paramétrage multilingue des contenus — D-035 |
| Équipes : liste, détail, membres, rôle par défaut | Écrans métier du module blog (portés, pas reconçus) — D-006 |
| Rôles et droits : liste, éditeur, comparaison, portées | Site public — D-023 |
| Audit : journal, détail, export | |
| Transverses : tableau de bord, notifications, palette de commandes, états (vide, chargement, erreur, 403) | |
| Accès mobile (React Native) aux fonctions retenues dans 01 | |

---

## 2. Glossaire

| Terme | Définition |
|---|---|
| **Organisation** | L'entité unique qui utilise l'instance Nitro (D-030). Porte les paramètres généraux. |
| **Utilisateur** | Personne qui possède un compte. Identifiée par son e-mail sur le web, par son numéro de téléphone sur le mobile (D-106). |
| **Invitation** | Proposition de compte envoyée à une adresse e-mail. Elle devient un utilisateur actif une fois acceptée. |
| **Statut d'utilisateur** | `invité`, `actif`, `suspendu`, `désactivé`. Voir §6.1. |
| **Suspension** | Blocage temporaire ou durable d'un compte, toujours motivé (liste « Motifs de suspension »). |
| **Désactivation** | Départ d'une personne de l'organisation : le compte ne se connecte plus, ses données et son historique restent, il peut être réactivé. Toujours motivée (liste « Motifs de départ »). Ce n'est pas une suppression (D-052, D-085). |
| **Session** | Connexion web ouverte d'un utilisateur (appareil, adresse, dernière activité). Peut être fermée à distance. |
| **Jeton d'accès** | Secret porté par l'app mobile ou un client API au nom d'un utilisateur. |
| **Clé API** | Secret de l'organisation, pour un système tiers. Affichée une seule fois. Distincte du jeton d'accès. |
| **Équipe** | Groupe d'utilisateurs. Peut avoir un **rôle par défaut** hérité par ses membres. |
| **Rôle** | Ensemble nommé de droits, chacun avec sa portée. Un utilisateur peut en avoir plusieurs (D-031). |
| **Rôle super** | Rôle marqué `is_super` : il possède tous les droits, présents et futurs. |
| **Rôle système** | Rôle marqué `is_system`, livré avec l'application, ni supprimable ni renommable : *Administrateur* (rôle super, non modifiable) et *Lecteur* (lecture seule) (D-089). |
| **Attribution directe** | Rôle donné nominativement à un utilisateur. Retirable depuis sa fiche. |
| **Attribution héritée** | Rôle reçu en tant que membre d'une équipe qui l'a comme rôle par défaut. Non retirable depuis la fiche (RG-07). |
| **Droit** (*capability*) | Action élémentaire, nommée `<module>.<action>` (ex. `users.invite`). **Déclaré dans le code** de chaque module, jamais créé à l'écran (D-021). |
| **Portée** | Étendue d'un droit dans un rôle : `propres` (ses données), `équipe` (celles des membres de ses équipes), `tout` (D-032). |
| **Droits effectifs** | Union des droits de tous les rôles d'un utilisateur, directs et hérités, avec la portée la plus large pour chaque droit (RG-05). |
| **Module** | Domaine fonctionnel livré dans le code (core, auth, users, teams, rbac, audit, settings, blog…). Certains peuvent être activés ou désactivés dans Paramètres › Modules. |
| **Référentiel** | Liste de valeurs administrables (Postes, Sites, Motifs de suspension, Motifs de départ) (D-086). Chaque liste indique où elle est « Utilisée par ». |
| **Valeur de référentiel** | Élément d'une liste : code, libellé, ordre, actif ou non. |
| **Champ personnalisé** | Champ ajouté sans code à une entité (Utilisateur, Équipe) : 6 types (Texte, Nombre, Date, Liste, Oui/Non, Fichier), obligatoire ou non, visible selon les rôles, affichable dans le tableau (D-090). |
| **Responsable hiérarchique** | Utilisateur dont dépend une personne dans l'organisation. Information de profil, sans effet sur les droits (D-091). Distinct du responsable d'équipe. |
| **Intégration** | Connexion à un service externe : SMTP, SMS, Microsoft Teams, Slack. |
| **Webhook** | Appel HTTP sortant vers une URL tierce lors d'événements choisis. |
| **Journal d'audit** | Trace non modifiable de chaque action qui change l'état du système : qui, quoi, sur quoi, avant/après, quand, d'où. |
| **Code d'audit** | Identifiant fermé d'un type d'événement d'audit (`user.invited`, `role.updated`…). La liste complète vit dans 05. |
| **Demande d'accès** | Requête envoyée depuis un écran 403 pour obtenir un droit manquant. |
| **Impersonation** | Navigation « en tant que » un autre utilisateur, par un administrateur. Existe dans le code (étape E). Son sort est fixé par D-044 : conservée, interdite sur un rôle super, tracée. |
| **Thème** | `sombre` ou `clair`. Chaque écran existe dans les deux (D-037). |
| **Langue d'interface** | `fr` ou `en`, choisie par l'utilisateur (D-035). |

---

## 3. Acteurs

| Acteur | Description | Exemples de droits typiques |
|---|---|---|
| **Super-administrateur** | Détient un rôle super. Configure tout, y compris les rôles. | tous |
| **Administrateur** | Gère utilisateurs, équipes, paramètres, selon ses rôles. | `users.*`, `teams.*`, `settings.*` |
| **Responsable d'équipe** | Gère les membres de ses équipes (portée `équipe`). | `users.view` (équipe), `teams.manage_members` (équipe) |
| **Utilisateur** | Gère son propre compte (profil, mot de passe, 2FA, sessions, thème, langue). | droits à portée `propres` |
| **Système** | Expire les invitations, envoie les notifications, appelle les webhooks. | — |
| **Service externe** | SMTP, SMS, Teams, Slack, fournisseurs SSO (Google, Microsoft), système tiers via clé API. | — |

Les rôles affichés dans la maquette (Manager, Comptable…) sont des **données d'exemple** créées par les seeders, pas des acteurs fixés dans le code.

---

## 4. Modèle conceptuel des données (MCD)

### 4.1 Entités

| Entité | Propriétés principales | Existe déjà dans le code ? |
|---|---|---|
| ORGANISATION | nom, logo, fuseau horaire, format de date, langue par défaut, thème par défaut | non (paramètres) |
| PARAMETRE | rubrique, clé, valeur | non |
| UTILISATEUR | nom, e-mail, téléphone (facultatif), mot de passe (empreinte), statut, langue, fuseau horaire, thème, 2FA activée, dernière connexion, poste (→ valeur), site (→ valeur), identifiant interne (ex. `USR-0042`) | oui, partiellement (`users`, module auth) |
| IDENTITE_EXTERNE | fournisseur (google, microsoft), identifiant chez le fournisseur | non |
| SECRET_2FA | secret chiffré, codes de secours (empreintes), date d'activation | non |
| INVITATION | e-mail, jeton (empreinte), expire le, statut | non |
| SESSION | appareil, adresse IP, dernière activité | oui (`sessions`) |
| JETON_ACCES | nom, empreinte, dernière utilisation | oui (jetons API, étape D) |
| SUSPENSION | date de début, date de fin (facultative), commentaire | non |
| DESACTIVATION | date, commentaire, réactivée le | non |
| EQUIPE | nom, description, actif | non |
| ROLE | nom, description, `is_super`, `is_system` | oui (`roles`) |
| DROIT | nom `<module>.<action>`, libellé, module — **déclaré dans le code, pas une table** | oui (`CapabilityCatalog`) |
| JOURNAL_AUDIT | code, date, adresse IP, état avant, état après | non (le blog journalise dans les logs) |
| LISTE_REFERENCE | code, libellé, « utilisée par » | non |
| VALEUR_REFERENCE | code, libellé, ordre, actif | non |
| CHAMP_PERSONNALISE | entité cible, code, libellé, type (6), options du type (format, unité, min, max, défaut, avec heure, liste source), obligatoire, afficher dans le tableau, actif | non |
| VALEUR_CHAMP | valeur | non |
| INTEGRATION | canal (smtp, sms, teams, slack), configuration chiffrée, état, dernier test | non |
| CLE_API | nom, préfixe visible, empreinte, dernière utilisation, révoquée le | non |
| WEBHOOK | URL, événements écoutés, secret (chiffré), actif | non |
| NOTIFICATION | type, données, lue le | non |
| DEMANDE_ACCES | droit ou écran demandé, message, statut | non |
| IMPORT | fichier, statut, lignes valides, lignes rejetées, compte rendu | non |

### 4.2 Associations et cardinalités

| Association | Entre | Cardinalités | Propriétés |
|---|---|---|---|
| POSSEDER (direct) | UTILISATEUR — ROLE | 0,n — 0,n | attribué le, attribué par |
| APPARTENIR | UTILISATEUR — EQUIPE | 0,n — 0,n | depuis le, responsable (oui/non) |
| AVOIR PAR DEFAUT | EQUIPE — ROLE | 0,1 — 0,n | — |
| ACCORDER | ROLE — DROIT | 0,n — 0,n | **portée** (`propres`, `équipe`, `tout`) |
| S'IDENTIFIER VIA | UTILISATEUR — IDENTITE_EXTERNE | 0,n — 1,1 | — |
| SECURISER | UTILISATEUR — SECRET_2FA | 0,1 — 1,1 | — |
| OUVRIR | UTILISATEUR — SESSION | 0,n — 1,1 | — |
| DETENIR | UTILISATEUR — JETON_ACCES | 0,n — 1,1 | — |
| SUBIR | UTILISATEUR — SUSPENSION | 0,n — 1,1 | — |
| MOTIVER | VALEUR_REFERENCE (Motifs de suspension) — SUSPENSION | 0,n — 1,1 | — |
| QUITTER | UTILISATEUR — DESACTIVATION | 0,n — 1,1 | — |
| JUSTIFIER | VALEUR_REFERENCE (Motifs de départ) — DESACTIVATION | 0,n — 1,1 | — |
| DEPENDRE DE | UTILISATEUR — UTILISATEUR (responsable hiérarchique) | 0,1 — 0,n | — |
| ALIMENTER | LISTE_REFERENCE — CHAMP_PERSONNALISE (type Liste) | 0,n — 0,1 | — |
| OCCUPER / RATTACHER | UTILISATEUR — VALEUR_REFERENCE (Postes, Sites) | 0,1 — 0,n | — |
| INVITER | UTILISATEUR (auteur) — INVITATION | 0,n — 1,1 | rôles et équipes proposés |
| CONTENIR | LISTE_REFERENCE — VALEUR_REFERENCE | 1,n — 1,1 | — |
| RENSEIGNER | CHAMP_PERSONNALISE — VALEUR_CHAMP | 0,n — 1,1 | — |
| VOIR | CHAMP_PERSONNALISE — ROLE | 0,n — 0,n | — |
| AGIR | UTILISATEUR (acteur) — JOURNAL_AUDIT | 0,n — 0,1 | 0 pour le Système |
| CONCERNER | JOURNAL_AUDIT — toute entité | 0,1 | type et identifiant de la cible |
| CREER | UTILISATEUR — CLE_API, WEBHOOK, IMPORT | 0,n — 1,1 | — |
| RECEVOIR | UTILISATEUR — NOTIFICATION | 0,n — 1,1 | — |
| DEMANDER | UTILISATEUR — DEMANDE_ACCES | 0,n — 1,1 | traitée par |

Une attribution héritée **n'est pas stockée** : elle se calcule à partir de APPARTENIR et AVOIR PAR DEFAUT. Cela garantit RG-07 et évite toute désynchronisation.

---

## 5. Règles de gestion

| Id | Règle |
|---|---|
| RG-01 | Il existe une seule organisation par instance (D-030). |
| RG-02 | L'e-mail d'un utilisateur est unique, sans tenir compte de la casse. Une adresse ne peut avoir qu'une invitation `en attente` à la fois. |
| RG-03 | Un utilisateur ne peut se connecter que s'il est `actif`. Un utilisateur `suspendu` ou `désactivé` perd immédiatement ses sessions et ses jetons d'accès. |
| RG-04 | Un droit n'existe que s'il est déclaré dans le code d'un module. L'écran des rôles ne crée pas de droits : il les accorde avec une portée. |
| RG-05 | Droits effectifs = union des droits des rôles directs et hérités. Pour un même droit, la portée la plus large l'emporte (`tout` > `équipe` > `propres`). Un rôle super a tous les droits avec la portée `tout`. |
| RG-06 | Portée `équipe` : l'utilisateur agit sur les données des membres de **toutes** les équipes auxquelles il appartient, et sur les siennes. (D-047) |
| RG-07 | Une attribution héritée ne se retire pas depuis la fiche utilisateur. On la retire en sortant l'utilisateur de l'équipe ou en changeant le rôle par défaut de l'équipe. |
| RG-08 | L'instance garde toujours au moins un utilisateur `actif` avec un rôle super. Toute action qui le ferait disparaître (suspension, désactivation, retrait du rôle, suppression du rôle) est refusée. (D-048) |
| RG-09 | Un utilisateur ne peut ni se suspendre ni se désactiver lui-même, ni retirer ses propres droits d'administration des rôles. (D-048) |
| RG-10 | La suppression d'un rôle passe par une confirmation. Elle est refusée tant que le rôle est attribué, directement ou comme rôle par défaut d'une équipe. Un rôle système ne se supprime jamais ; le rôle Administrateur ne se modifie pas. (D-049, D-089) |
| RG-11 | La suppression d'une équipe exige de saisir son nom en majuscules. Les membres perdent les attributions héritées de cette équipe. |
| RG-12 | Une valeur de référentiel déjà utilisée ne se supprime pas : on la désactive. Son code devient non modifiable. Une valeur inactive reste affichée là où elle est déjà utilisée mais n'est plus proposée. |
| RG-13 | Un champ personnalisé n'est visible et modifiable que par les rôles qui y ont accès. Un champ utilisé se désactive au lieu d'être supprimé (même logique que RG-12). |
| RG-14 | Toute suspension a un motif pris dans la liste « Motifs de suspension ». Toute désactivation a un motif pris dans la liste « Motifs de départ ». (D-085) |
| RG-15 | Une invitation expire après un délai fixé dans Paramètres › Authentification (7 jours par défaut). (D-050). Une invitation expirée peut être renvoyée. Cela crée une nouvelle invitation. |
| RG-16 | Le secret d'une clé API n'est affiché qu'à sa création. Seuls son préfixe et son empreinte sont conservés. Une clé révoquée ne se réactive pas. |
| RG-17 | Si la 2FA est rendue obligatoire (réglage global, ou rôle qui l'exige : D-117), un utilisateur sans 2FA doit l'activer à sa prochaine connexion avant d'accéder au reste. La liste « Sans 2FA » sert à suivre ces comptes. |
| RG-18 | Toute action qui modifie l'état produit **exactement une** entrée d'audit, avec un code de la liste fermée (05). Le journal ne se modifie ni ne se supprime depuis l'application. |
| RG-19 | Toute action qui modifie passe par une policy **avant** la validation des données (D-024). Un refus donne un écran ou une réponse 403, avec la possibilité de faire une demande d'accès. |
| RG-20 | La désactivation d'un module masque ses écrans et ses entrées de menu. Ses droits restent dans les rôles mais n'ont plus d'effet. Le socle (core, auth, users, teams, rbac, audit, settings) ne se désactive pas. (D-051) |
| RG-21 | Thème et langue sont des préférences de l'utilisateur. L'organisation fixe les valeurs par défaut des nouveaux comptes. |
| RG-22 | Chaque bouton, lien ou icône cliquable a une destination définie (écran, modale, état). Une icône sans libellé a une infobulle (D-042). |
| RG-23 | Les secrets (2FA, intégrations, webhooks) sont stockés chiffrés. Les mots de passe, jetons, clés et codes de secours sont stockés sous forme d'empreinte. |
| RG-24 | Une équipe qui a un responsable en garde toujours un : on ne retire pas le responsable de l'équipe (ni ne lui ôte ce rôle) sans avoir d'abord désigné un autre membre responsable. (D-092) |
| RG-26 | Le numéro de téléphone d'un utilisateur est enregistré au format international (E.164, ex. `+2250708091011`), à partir de l'indicatif par défaut de l'organisation si l'utilisateur ne le saisit pas. Il est facultatif, mais unique s'il est renseigné. Sans numéro, on ne peut pas se connecter à l'app mobile. (D-106) |
| RG-25 | Le responsable hiérarchique d'un utilisateur est un autre utilisateur, jamais lui-même. Le fuseau horaire d'un utilisateur vaut par défaut celui de l'organisation. (D-091) |

---

## 6. Cycles de vie

### 6.1 Utilisateur

```text
           accepter l'invitation
 invité ─────────────────────────▶ actif ◀──────────┬───────────────┐
   │                                 │  │           │ réactiver     │ réactiver
   │ invitation expirée/révoquée     │  │ suspendre │ (ou fin de    │
   ▼                                 │  ▼           │  suspension)  │
 (pas de compte)                     │ suspendu ────┘               │
                                     │  │ désactiver                │
                                     ▼  ▼                           │
                                   désactivé ───────────────────────┘
```

Suspendre = blocage temporaire, motif « Motifs de suspension ». Désactiver = départ, motif « Motifs de départ » ; un compte suspendu peut aussi être désactivé. Import d'un fichier : chaque ligne valide crée un utilisateur `invité`. Suppression définitive d'un compte : non prévue en v1. (D-052, D-085)

### 6.2 Invitation

`en attente` → `acceptée` | `expirée` | `révoquée`. Seule une invitation `en attente` peut être acceptée.

### 6.3 Valeur de référentiel, champ personnalisé, équipe

`actif` ⇄ `inactif`. Suppression autorisée seulement si l'élément n'a jamais été utilisé (RG-12, RG-13).

### 6.4 Clé API

`active` → `révoquée` (définitif).

### 6.5 Demande d'accès

`envoyée` → `accordée` | `refusée`. Une demande accordée débouche sur une attribution de rôle faite par un administrateur : elle n'accorde pas de droit à elle seule.

### 6.6 Intégration

`non configurée` → `configurée` → `testée OK` | `en erreur`. Un test est relancé à chaque modification de la configuration.

---

## 7. Modèle conceptuel des traitements (MCT, résumé)

| Événement déclencheur | Opération | Règles | Résultat |
|---|---|---|---|
| Un admin invite une adresse | Créer l'invitation, envoyer le mail | RG-02, RG-15 | Invitation `en attente`, audit `user.invited` |
| L'invité ouvre le lien | Vérifier le jeton, créer le compte, appliquer rôles et équipes proposés | RG-02, RG-15 | Utilisateur `actif`, audit `invitation.accepted` |
| Un admin importe un fichier | Valider chaque ligne, créer les invitations | RG-02 | Import `terminé` avec compte rendu |
| Un admin suspend un compte | Vérifier le motif et RG-08/09, fermer les sessions, révoquer les jetons | RG-03, RG-08, RG-09, RG-14 | Utilisateur `suspendu`, audit `user.suspended` |
| Un admin désactive un ou plusieurs comptes | Vérifier le motif et RG-08/09 (son propre compte est exclu de la sélection), fermer les sessions, révoquer les jetons | RG-03, RG-08, RG-09, RG-14 | Utilisateurs `désactivé`, un audit `user.deactivated` par compte |
| Un admin retire un membre d'une équipe | Refuser si c'est le responsable sans remplaçant | RG-24 | Audit `team.member_removed` |
| Un admin modifie un rôle | Enregistrer droits et portées | RG-04, RG-05, RG-08 | Audit `role.updated` (avec avant/après) |
| Un admin change le rôle par défaut d'une équipe | Recalcul implicite des droits des membres | RG-05, RG-07 | Audit `team.default_role_changed` |
| Un utilisateur arrive sur un écran interdit | Afficher le 403 et proposer la demande d'accès | RG-19 | Demande `envoyée`, notification aux admins |
| Échéance d'une invitation | Passer l'invitation à `expirée` (tâche planifiée) | RG-15 | Audit `invitation.expired` (acteur : Système) |
| Un événement abonné survient | Appeler les webhooks concernés (hors de l'action) | D-024, D-026 | Tentative tracée |

Les codes d'audit cités sont indicatifs. La liste fermée et définitive sera dans 05.

---

## 8. Points ouverts

Aucun au 2026-12-19 : toutes les décisions citées sont au statut *Décidé* dans 07.
