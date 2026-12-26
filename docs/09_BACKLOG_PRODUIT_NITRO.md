# 09 — Backlog produit · Nitro

| Champ | Valeur |
|---|---|
| Version | 0.4 |
| Date | 2026-12-19 |
| Statut | **Validé** par le porteur le 2026-12-19 |
| Dépend de | 01 (FR, priorités), 06 (tâches), 08 (livraisons = vagues), 07 (D-003) |
| Contrôle | `bun scripts/couverture.ts` vérifie la cohérence de ce backlog (§5) et **calcule les comptes** par priorité, vague et statut. Ce document n'en contient aucun écrit à la main |
| Préséance | Le registre 07 fait foi (D-001). |

---

## 1. Règles du backlog

1. **Une story = un besoin livrable et vérifiable**, rattaché à une tâche de 06 et à au moins une exigence de 01 (sauf les stories techniques `SOC-*` et de maquette `MAQ-*`).
2. **Priorité (MoSCoW)** : celle de la plus haute exigence couverte (M > S > C). Une story technique ou de maquette est M. Le script vérifie cette règle.
3. **Vague = livraison de 08** (LIV-0 à LIV-8). **Rang** : ordre global de réalisation, unique, croissant de vague en vague (le script refuse un rang de LIV-5 placé avant un rang de LIV-4).
4. **Statuts (liste fermée)** :

| Statut | Signification |
|---|---|
| `À faire` | pas commencée |
| `En cours` | en construction |
| `Construite` | compile, tests verts, livrée dans `SETUP.md`, **pas encore vérifiée** par le porteur |
| `Terminée` | vérifiée au point d'arrêt de sa livraison, avec une date dans le journal de 08 §4 (D-003) |
| `Reportée` | sortie de la v1 ; motif et décision D-xxx en colonne Remarque |

5. Une story ne passe à `Terminée` que si **toute sa livraison** est vérifiée. Une réserve notée au journal la laisse en `Construite`.
6. Ajouter une story : nouveau numéro dans son module, jamais de renumérotation, rang inséré par décimale si besoin (`41.5`), exigence de 01 citée ou créée d'abord.

Modules : `SOC` socle et transverses · `PORT` portage Vue · `MAQ` maquette · `AUTH` authentification · `CPT` mon compte · `USR` utilisateurs · `EQP` équipes · `RBAC` rôles et droits · `AUD` audit · `PAR` paramètres · `REF` référentiels · `INT` intégrations · `NOT` notifications · `MOB` mobile.

## 2. Backlog

<!-- backlog:debut -->

| Rang | Id | Story | Prio | Vague | Couvre | Tâche | Statut |
|---|---|---|---|---|---|---|---|
| 1 | SOC-01 | En tant que porteur, je veux vérifier l'étape G2 avant de construire dessus, afin de partir d'une base saine. | M | LIV-0 | NFR-10 | T0-01 | Terminée |
| 2 | MAQ-00 | En tant que porteur, je veux que la documentation soit rapprochée de la maquette, afin qu'écrans, jetons et données concordent. | M | LIV-0 | — | T0-02 | Terminée |
| 3 | SOC-02 | En tant que développeur, je veux un workspace Bun avec les paquets partagés, afin que web et mobile utilisent les mêmes types, textes et jetons. | M | LIV-0 | NFR-07 | T0-03 | Terminée |
| 4 | SOC-03 | En tant que porteur, je veux un script de couverture, afin de savoir à tout moment ce qui n'est pas couvert. | M | LIV-0 | — | T0-04 | Terminée |
| 4.1 | MAQ-06 | En tant que porteur, je veux la vitrine et la coque (barre latérale à 5 places, « Autres modules ») maquettées. | M | LIV-1 | — | TM-06 | Terminée |
| 4.2 | SOC-12 | En tant que visiteur, je veux un site vitrine sur `/` qui mène à la connexion, et en tant que développeur, des routes rangées en trois fichiers par module. | M | LIV-1 | FR-107 | T1-06 | Construite |
| 4.3 | SOC-15 | En tant que porteur, je veux qu'aucune liste ne soit écrite en dur dans les fronts, afin que menus et listes suivent toujours les données et les droits. | M | LIV-1 | NFR-11, CA-30 | T1-07 | À faire |
| 5 | PORT-01 | En tant qu'utilisateur, je veux retrouver l'application dans la coque de la maquette, en sombre ou en clair, afin d'avoir une interface cohérente, avec une barre latérale qui reste courte quels que soient les modules. | M | LIV-1 | FR-105, FR-108, CA-25 | T1-01 | Construite |
| 6 | PORT-02 | En tant que développeur, je veux les composants de base de la maquette en Vue, accessibles, afin de construire chaque écran avec les mêmes pièces. | M | LIV-1 | NFR-03 | T1-02 | Construite |
| 7 | PORT-03 | En tant qu'utilisateur, je veux passer de FR à EN sans aucun texte oublié, afin d'utiliser l'outil dans ma langue. | M | LIV-1 | NFR-04, CA-23 | T1-03 | Construite |
| 8 | PORT-04 | En tant qu'utilisateur, je veux que les pages existantes (connexion, utilisateurs, blog) fonctionnent comme avant, afin que le portage ne casse rien. | M | LIV-1 | SEC-15 | T1-04 | Construite |
| 9 | PORT-05 | En tant que développeur, je veux retirer React et vérifier les types Vue, afin de n'avoir qu'un seul front web. | M | LIV-1 | NFR-09 | T1-05 | Construite |
| 10 | SOC-04 | En tant que développeur, je veux les tables existantes mises à jour (statut, langue, thème, portée), afin de préparer les fonctions du socle. | M | LIV-2 | — | T2-01 | À faire |
| 11 | RBAC-01 | En tant qu'administrateur, je veux que chaque droit soit vérifié côté serveur avec sa portée, afin que masquer un bouton ne soit jamais la seule protection. | M | LIV-2 | FR-086, FR-106, SEC-04, NFR-02, CA-18, CA-22, CA-24 | T2-02 | À faire |
| 12 | AUD-01 | En tant qu'auditeur, je veux que chaque modification écrive une entrée d'audit dans la même transaction, afin qu'aucune action ne passe inaperçue. | M | LIV-2 | CA-20 | T2-03 | À faire |
| 13 | SOC-05 | En tant qu'administrateur, je veux que les envois partent en arrière-plan avec réessais, afin qu'une panne de service externe ne bloque jamais mon action. | M | LIV-2 | NFR-08 | T2-04 | À faire |
| 14 | PAR-01 | En tant que développeur, je veux lire les paramètres typés avec leurs valeurs par défaut, afin que chaque module respecte la configuration de l'organisation. | M | LIV-2 | — | T2-05 | À faire |
| 15 | SOC-06 | En tant que développeur, je veux des contrôles d'architecture et un format d'erreur unique, afin que la structure reste propre en grandissant. | M | LIV-2 | NFR-06 | T2-06 | À faire |
| 16 | MAQ-01 | En tant que porteur, je veux les écrans d'authentification maquettés, afin de les construire sans les improviser. | M | LIV-3 | — | TM-01 | Terminée |
| 17 | MAQ-02 | En tant que porteur, je veux les fenêtres d'activation de la 2FA maquettées (Mon compte réutilise la fiche, D-087). | M | LIV-3 | — | TM-02 | Terminée |
| 18 | AUTH-01 | En tant qu'utilisateur, je veux me connecter et me déconnecter en sécurité, afin d'accéder à mon espace. | M | LIV-3 | FR-001, FR-002, SEC-01, SEC-02, SEC-03, SEC-07 | T3-01 | À faire |
| 19 | AUTH-02 | En tant qu'utilisateur, je veux réinitialiser mon mot de passe oublié, afin de retrouver l'accès sans l'aide d'un administrateur. | M | LIV-3 | FR-003, SEC-09, CA-02 | T3-02 | À faire |
| 20 | AUTH-03 | En tant qu'utilisateur, je veux activer la 2FA et utiliser mes codes de secours, afin de protéger mon compte. | M | LIV-3 | FR-006, FR-007, FR-008, CA-06 | T3-03 | À faire |
| 21 | AUTH-04 | En tant qu'administrateur, je veux rendre la 2FA obligatoire, afin que tous les comptes soient protégés. | M | LIV-3 | FR-009, CA-05 | T3-03 | À faire |
| 22 | AUTH-05 | En tant qu'utilisateur, je veux me connecter avec Google ou Microsoft, afin de ne pas gérer un mot de passe de plus. | M | LIV-3 | FR-004, SEC-10, CA-03 | T3-04 | À faire |
| 23 | CPT-01 | En tant qu'utilisateur, je veux modifier mon profil et mon mot de passe. | M | LIV-3 | FR-011 | T3-05 | À faire |
| 24 | CPT-02 | En tant qu'utilisateur, je veux voir et fermer mes sessions, afin de couper un appareil perdu. | S | LIV-3 | FR-010 | T3-05 | À faire |
| 25 | CPT-03 | En tant qu'utilisateur, je veux choisir mon thème et ma langue, et les retrouver partout. | M | LIV-3 | FR-012 | T3-05 | À faire |
| 26 | MAQ-03 | En tant que porteur, je veux les compléments admin maquettés (accueil, invitations, demandes d'accès, confirmations, 404). | M | LIV-4 | — | TM-03 | Terminée |
| 27 | MAQ-04 | En tant que porteur, je veux l'impersonation maquettée (bandeau, confirmation). | M | LIV-4 | — | TM-04 | Terminée |
| 28 | EQP-01 | En tant qu'administrateur, je veux voir les équipes en grille ou en liste. | M | LIV-4 | FR-070 | T4-01 | À faire |
| 29 | EQP-02 | En tant qu'administrateur, je veux créer et modifier une équipe avec un rôle par défaut, afin de donner des droits à tout un groupe. | M | LIV-4 | FR-071, FR-072 | T4-01 | À faire |
| 30 | EQP-03 | En tant que responsable, je veux ajouter et retirer des membres, les droits hérités suivant immédiatement. | M | LIV-4 | FR-073, CA-15 | T4-01 | À faire |
| 31 | EQP-04 | En tant qu'administrateur, je veux supprimer une équipe en confirmant son nom, afin d'éviter une suppression par erreur. | M | LIV-4 | FR-074, CA-16 | T4-01 | À faire |
| 32 | USR-01 | En tant qu'administrateur, je veux chercher et filtrer les utilisateurs selon ma portée, afin de trouver vite un compte. | M | LIV-4 | FR-050, FR-061, CA-14 | T4-02 | À faire |
| 33 | USR-02 | En tant qu'administrateur, je veux la fiche d'un utilisateur avec ses droits effectifs et leur origine, afin de comprendre ce qu'il peut faire. | M | LIV-4 | FR-053, FR-063 | T4-03 | À faire |
| 34 | USR-03 | En tant qu'administrateur, je veux gérer les équipes et les sessions d'un utilisateur depuis sa fiche. | M | LIV-4 | FR-054, FR-055 | T4-03 | À faire |
| 35 | USR-04 | En tant qu'administrateur, je veux attribuer et retirer un rôle direct, les rôles hérités restant protégés. | M | LIV-4 | FR-057, CA-12 | T4-03 | À faire |
| 36 | USR-05 | En tant qu'administrateur, je veux inviter des personnes qui activent leur compte par un lien, afin de ne jamais connaître leur mot de passe. | M | LIV-4 | FR-005, FR-051, CA-04, CA-27 | T4-04 | À faire |
| 37 | USR-06 | En tant qu'administrateur, je veux importer des utilisateurs depuis un CSV avec un compte rendu. | S | LIV-4 | FR-052, SEC-12, CA-11 | T4-05 | À faire |
| 38 | USR-07 | En tant qu'administrateur, je veux suspendre et réactiver un compte avec un motif, sans jamais pouvoir bloquer l'administration. | M | LIV-4 | FR-059, SEC-08, SEC-16, CA-01, CA-13 | T4-06 | À faire |
| 39 | USR-08 | En tant qu'administrateur, je veux envoyer un lien de réinitialisation à un utilisateur. | M | LIV-4 | FR-058 | T4-07 | À faire |
| 40 | USR-09 | En tant qu'administrateur, je veux agir sur plusieurs utilisateurs à la fois (attribuer un rôle, changer d'équipe, suspendre, désactiver au départ). | S | LIV-4 | FR-060 | T4-08 | À faire |
| 41 | USR-10 | En tant qu'administrateur, je veux naviguer en tant qu'un utilisateur pour l'aider, de façon visible et tracée. | S | LIV-4 | FR-062, SEC-13 | T4-09 | À faire |
| 42 | RBAC-02 | En tant qu'administrateur, je veux lister, créer, dupliquer un rôle ou copier ses droits. | M | LIV-5 | FR-080, FR-081 | T5-01 | À faire |
| 43 | RBAC-03 | En tant qu'administrateur, je veux régler les droits et portées d'un rôle avec un résumé en clair. | M | LIV-5 | FR-082, FR-083 | T5-01 | À faire |
| 44 | RBAC-04 | En tant qu'administrateur, je veux supprimer un rôle inutilisé, et être arrêté s'il est attribué. | M | LIV-5 | FR-085, CA-17 | T5-02 | À faire |
| 45 | RBAC-05 | En tant qu'administrateur, je veux comparer deux rôles côte à côte. | S | LIV-5 | FR-084, CA-19 | T5-02 | À faire |
| 46 | AUD-02 | En tant qu'auditeur, je veux filtrer le journal et voir l'avant/après d'une entrée. | M | LIV-5 | FR-090, FR-091 | T5-04 | À faire |
| 47 | AUD-03 | En tant qu'administrateur, je veux voir l'activité d'un utilisateur sur sa fiche. | S | LIV-5 | FR-056 | T5-04 | À faire |
| 48 | AUD-04 | En tant qu'auditeur, je veux exporter le journal filtré en CSV. | S | LIV-5 | FR-092, CA-21 | T5-04 | À faire |
| 49 | PAR-02 | En tant qu'administrateur, je veux régler les paramètres généraux, d'apparence et d'authentification sans perdre de modification. | M | LIV-6 | FR-020, FR-021, FR-022, FR-025, FR-026, CA-07 | T6-01 | À faire |
| 50 | PAR-03 | En tant qu'administrateur, je veux régler les notifications, activer ou désactiver les modules et fixer leur ordre dans la barre latérale. | S | LIV-6 | FR-023, FR-024, FR-109, CA-28 | T6-01 | À faire |
| 51 | REF-01 | En tant qu'administrateur, je veux gérer les listes de référence sans casser les données qui les utilisent. | M | LIV-6 | FR-030, FR-031, FR-032, CA-08 | T6-02 | À faire |
| 52 | REF-02 | En tant qu'administrateur, je veux ajouter des champs personnalisés visibles selon les rôles. | M | LIV-6 | FR-033, FR-034, CA-09 | T6-03 | À faire |
| 53 | INT-01 | En tant qu'administrateur, je veux configurer et tester l'envoi de mails. | M | LIV-6 | FR-040, SEC-05 | T6-04 | À faire |
| 54 | INT-02 | En tant qu'administrateur, je veux configurer et tester l'envoi de SMS (simulé en v1). | S | LIV-6 | FR-041 | T6-04 | À faire |
| 55 | INT-03 | En tant qu'administrateur, je veux connecter Teams et Slack (simulés en v1). | C | LIV-6 | FR-042 | T6-04 | À faire |
| 56 | INT-04 | En tant qu'administrateur, je veux créer et révoquer des clés API dont le secret n'est montré qu'une fois. | S | LIV-6 | FR-043, SEC-06, CA-10 | T6-05 | À faire |
| 57 | INT-05 | En tant qu'administrateur, je veux des webhooks signés vers d'autres systèmes. | S | LIV-6 | FR-044, SEC-11 | T6-06 | À faire |
| 58 | SOC-07 | En tant qu'utilisateur, je veux un accueil adapté à mes droits, et l'administrateur un tableau de bord cliquable. | M | LIV-7 | FR-100 | T7-01 | À faire |
| 58.1 | SOC-14 | En tant qu'administrateur, je veux composer l'accueil admin et l'accueil membre avec les widgets des modules, afin que chacun voie d'abord ce qui compte. | S | LIV-7 | FR-110, CA-29 | T7-06 | À faire |
| 59 | NOT-01 | En tant qu'utilisateur, je veux recevoir et lire mes notifications. | S | LIV-7 | FR-101 | T7-02 | À faire |
| 60 | SOC-08 | En tant qu'utilisateur expert, je veux une palette de commandes au clavier. | C | LIV-7 | FR-102 | T7-03 | À faire |
| 61 | SOC-09 | En tant qu'utilisateur, je veux des états clairs (vide, chargement, erreur, introuvable). | M | LIV-7 | FR-104 | T7-04 | À faire |
| 62 | SOC-10 | En tant qu'utilisateur, je veux demander un accès depuis un écran refusé. | M | LIV-7 | FR-103 | T5-03 | À faire |
| 63 | RBAC-06 | En tant qu'administrateur, je veux traiter les demandes d'accès en attribuant un rôle. | S | LIV-7 | FR-087 | T5-03 | À faire |
| 64 | SOC-11 | En tant que porteur, je veux une application web rapide, accessible et complète en FR/EN et dans les deux thèmes. | M | LIV-7 | NFR-01, NFR-03, CA-23, CA-25 | T7-05 | À faire |
| 65 | MAQ-05 | En tant que porteur, je veux les écrans mobiles maquettés. | M | LIV-8 | — | TM-05 | Terminée |
| 66 | MOB-01 | En tant que développeur, je veux l'app Expo avec Uniwind, les jetons et les langues validés sur un écran de démonstration. | M | LIV-8 | NFR-05 | T8-01 | À faire |
| 67 | MOB-02 | En tant qu'utilisateur mobile, je veux me connecter avec mon numéro de téléphone (mot de passe, 2FA, SSO) et rester connecté en sécurité. | M | LIV-8 | FR-001, FR-003, FR-004, FR-007, FR-009, FR-013, SEC-14, CA-26, CA-31 | T8-02 | À faire |
| 68 | MOB-03 | En tant qu'utilisateur mobile, je veux un accueil qui me montre mes notifications non lues et la sécurité de mon compte. | M | LIV-8 | FR-111 | T8-03 | À faire |
| 69 | MOB-04 | En tant qu'utilisateur mobile, je veux mes notifications, mon profil, mes préférences et l'écran d'accès refusé. | M | LIV-8 | FR-002, FR-011, FR-012, FR-101, FR-103, FR-104 | T8-04 | À faire |
| 70 | SOC-13 | En tant que porteur, je veux retirer le module blog d'essai à la clôture, afin que le produit ne garde que ce qui sert. | M | LIV-8 | — | T8-05 | À faire |

<!-- backlog:fin -->

## 3. Dettes connues

Elles sont suivies dans 07 §6 et ne sont pas dupliquées ici. Chacune est soldée par une story :

| Dette (07 §6) | Story |
|---|---|
| Étape G2 non vérifiée | SOC-01 |
| Pages React existantes | PORT-04, PORT-05 |
| Messages de validation en français littéral | PORT-03 |
| Blog qui journalise dans les logs, pas dans l'audit | AUD-01 (harnais CA-20 étendu au blog), puis SOC-13 (retrait, D-098) |

## 4. Hors v1

Voir 07 §5 (reporté) et 01 §9. Une story `Reportée` reste dans le tableau avec sa décision.

## 5. Contrôles automatiques

`bun scripts/couverture.ts` vérifie sur la section balisée du §2 :

1. identifiants uniques ; rangs uniques et croissants **dans l'ordre des vagues** ;
2. statut dans la liste fermée du §1 ;
3. chaque tâche citée existe dans 06, chaque exigence citée existe dans 01 ;
4. **chaque FR de 01 est porté par au moins une story** ;
5. priorité de chaque story = plus haute priorité de ses FR (stories sans FR : M) ;
6. vague de la story = livraison de sa tâche dans 08 ;
7. il **affiche les comptes** par priorité, par vague et par statut.

## 6. Décisions introduites par ce document

D-084 (validée le 2026-12-19) : les comptes du backlog ne sont jamais écrits à la main, ils sont calculés par le script de couverture (leçon AGREMENTS : le tableau des comptes y était périmé).
