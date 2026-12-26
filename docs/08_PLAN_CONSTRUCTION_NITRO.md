# 08 — Plan de construction · Nitro (livraisons et points d'arrêt)

| Champ | Valeur |
|---|---|
| Version | 0.2 |
| Date | 2026-12-19 |
| Statut | **Validé** par le porteur le 2026-12-19 |
| Dépend de | 06 (tâches Tn-nn, TM-0n), 07 (D-002 point d'arrêt, D-003 définition de « terminé ») |
| Préséance | Le registre 07 fait foi (D-001). |

---

## 1. Règles

1. **Une livraison = un ensemble de tâches de 06** qui laisse l'application utilisable et vérifiable de bout en bout.
2. **Point d'arrêt à chaque livraison** (D-002) :
   - Claude construit, compile et teste ;
   - Claude écrit l'étape correspondante dans `SETUP.md` (commandes à lancer, résultats attendus) ;
   - le porteur vérifie (« vérifie LIV-n ») ;
   - **la livraison suivante ne commence pas** tant que le résultat n'est pas noté dans le journal (§4).
3. **Condition d'entrée** : les tâches de maquette (TM-0n) dont la livraison a besoin sont terminées, et aucune des décisions utilisées n'est au statut *Proposé*.
4. **Condition de sortie** : les tâches répondent à la définition de « terminé » (D-003) ; `cargo test`, `bun run types:check` et `bun scripts/couverture.ts` passent ; les CA listés sont vérifiés.
5. Une anomalie trouvée au point d'arrêt est corrigée **dans la livraison en cours**. Elle ne glisse pas dans la suivante.
6. Les étapes de `SETUP.md` suivent les lettres déjà utilisées (A à G2) : **H à P**.

## 2. Vue d'ensemble

| Livraison | Étape SETUP | Contenu | Tâches de 06 | Prérequis maquette |
|---|---|---|---|---|
| LIV-0 | H | Préalables : vérifier G2, workspace Bun, script de couverture, rapprochement avec la maquette | T0-01, T0-02, T0-03, T0-04 | — |
| LIV-1 | I | Routes en trois fichiers et vitrine, puis portage Vue sur la nouvelle coque : même application, deux thèmes, FR/EN | T1-06, T1-01, T1-07, T1-02, T1-03, T1-04, T1-05, T1-08 | TM-06 |
| LIV-2 | J | Fondations du back-end : droits et portées, audit, queue, paramètres, contrôles d'architecture | T2-01, T2-02, T2-03, T2-04, T2-05, T2-06 | — |
| LIV-3 | K | Authentification et compte | T3-01, T3-02, T3-03, T3-04, T3-05 | TM-01, TM-02 |
| LIV-4 | L | Utilisateurs et équipes | T4-01, T4-02, T4-03, T4-04, T4-05, T4-06, T4-07, T4-08, T4-09 | TM-03, TM-04 |
| LIV-5 | M | Rôles et audit | T5-01, T5-02, T5-04 | — |
| LIV-6 | N | Paramètres, référentiels, intégrations | T6-01, T6-02, T6-03, T6-04, T6-05, T6-06 | — |
| LIV-7 | O | Éléments transverses, demandes d'accès, finitions web | T7-01, T7-02, T7-03, T7-04, T7-05, T7-06, T5-03 | — |
| LIV-8 | P | Mobile, puis clôture de la v1 (dont le retrait du blog) | T8-01, T8-02, T8-03, T8-04, T8-05 | TM-05 |

T5-03 (demandes d'accès) passe en LIV-7 car elle dépend des notifications (T7-02).
T8-01 (création de l'app Expo et écran de démonstration) peut être avancée **en parallèle dès LIV-1** si le porteur le souhaite, pour lever tôt le risque Uniwind (06 §6). Elle reste alors sans lien avec l'API jusqu'à LIV-8.

## 3. Détail des livraisons

### LIV-0 — Préalables (étape H)

**But** : partir d'une base vérifiée et outillée.

| Vérification par le porteur | Résultat attendu |
|---|---|
| `docker compose up -d` puis, dans `apps\backend`, `laravel migrate:status` | toutes les migrations en `ran` |
| `cargo test` | les 57 tests actuels passent (G2 vérifiée) |
| `bun install` à la racine | un seul `bun.lock` à la racine ; plus de `package-lock.json` dans `apps/backend` |
| `bun run dev` dans `apps\backend` (ou `laravel dev`) | l'application démarre comme avant |
| `bun scripts/couverture.ts` | 0 erreur |
| Rapprochement avec la maquette (T0-02) | 03 §9.3 et 04 §12 traités, ou reportés et notés dans le journal si pen.dev reste illisible |

CA vérifiés : aucun (base technique).

### LIV-1 — Portage Vue (étape I)

**But** : la même application qu'aujourd'hui (connexion, administration des utilisateurs, blog), mais en Vue, avec les composants de la maquette, les deux thèmes et les deux langues. Elle commence par T1-06 (routes en trois fichiers, vitrine `/`).

**Entrée** : TM-06 maquetté (vitrine, barre latérale, M07).

| Vérification | Résultat attendu |
|---|---|
| `laravel route:list` après T1-06 | mêmes routes qu'avant, plus `/` (vitrine) et `/app` ; chaque module a `routes/site.rs`, `app.rs`, `api.rs` (test d'architecture) |
| `/` sans session, puis connexion | vitrine S00, puis `/admin` (admin) ou `/app` (membre) |
| Barre latérale | Accueil + modules visibles + ⋯ seulement s'il y a plus de 5 modules ; entrées sans droit absentes |
| `bun run types:check` | `vue-tsc` sans erreur ; aucune dépendance React dans `package.json` |
| `cargo test` | tous les tests passent, y compris le test i18n et le test des pages `.vue` |
| Parcours manuel : connexion, liste des utilisateurs, création d'un article avec image | identique à avant le portage |
| Bascule thème sombre / clair | toutes les pages portées s'affichent correctement (CA-25) |
| Bascule FR / EN | aucun texte français restant, messages de validation compris (CA-23) |
| `bun run statiques` | passe ; une liste d'options ajoutée en dur dans un composant le fait échouer ; retirer un droit retire l'entrée de menu (CA-30) |

CA vérifiés : CA-23 (pages portées), CA-25 (pages portées).

### LIV-2 — Fondations du back-end (étape J)

**But** : les mécanismes dont toutes les livraisons suivantes ont besoin. Peu de changements visibles à l'écran.

| Vérification | Résultat attendu |
|---|---|
| `laravel migrate:fresh --seed` | base recréée (D-080) ; colonnes `scope`, `status`, `locale`, `theme` présentes |
| `cargo test` | tests des droits (autorisé / 403 / 404 hors portée), harnais d'audit CA-20, test d'architecture avec le tableau de 02 §4.2 |
| Ajout temporaire d'un droit dans le module blog, puis redémarrage | il apparaît dans le catalogue sans migration (CA-18, CA-24) |
| `cargo run -- queue:work` dans un second terminal | le worker démarre et traite un job de test |
| Appel d'une route admin avec un compte sans droit | 403 (web) ou JSON `{error: {key, code}}` (API) (CA-22) |

CA vérifiés : CA-18, CA-20 (harnais), CA-22, CA-24.

### LIV-3 — Authentification et compte (étape K)

**Entrée** : TM-01 et TM-02 maquettés (sombre et clair).

| Vérification | Résultat attendu |
|---|---|
| Connexion, déconnexion avec confirmation | conforme à S01 et M05 |
| 6 mots de passe faux en une minute | blocage temporaire (ERR-002) |
| Mot de passe oublié avec une adresse inconnue | même message qu'avec une adresse connue, aucun mail dans le log (CA-02) |
| Activer la 2FA, se reconnecter, utiliser un code de secours deux fois | QR code, puis code demandé ; le second usage du code de secours est refusé (CA-06) |
| Rendre la 2FA obligatoire (en base ou par seeder, l'écran vient en LIV-6), se connecter sans 2FA | seul l'écran S06 est accessible (CA-05) |
| SSO Google (si des identifiants de test sont fournis) avec une adresse inconnue | refus (CA-03) ; sinon vérifié par les tests seulement, noté dans le journal |
| Mon compte : changer de thème et de langue, se reconnecter ailleurs | préférences conservées |

CA vérifiés : CA-02, CA-03, CA-05, CA-06.

### LIV-4 — Utilisateurs et équipes (étape L)

**Entrée** : TM-03 et TM-04 maquettés.

| Vérification | Résultat attendu |
|---|---|
| Inviter une adresse, ouvrir le lien depuis le log des mails, définir le mot de passe | compte actif, invitation acceptée |
| Faire expirer une invitation (date en base ou commande planifiée) | E23, puis renvoi possible (CA-04) |
| Arrêter le worker, inviter, relancer le worker | invitation créée tout de suite, mail envoyé à la reprise (CA-27) |
| Importer un CSV de 10 lignes dont 2 invalides | 8 invitations, 2 rejets motivés (CA-11) |
| Créer l'équipe Finance avec un rôle par défaut, y ajouter un membre | rôle « hérité de Finance » sur sa fiche, sans bouton Retirer (CA-12) ; le retirer de l'équipe lui retire le droit (CA-15) |
| Supprimer une équipe | bouton actif seulement après saisie exacte du nom (CA-16) |
| Responsable avec `users.update` en portée équipe | modifie un membre ; 404 sur un utilisateur hors de ses équipes (CA-14) |
| Suspendre un compte, puis tenter de s'y connecter | refus, sessions fermées (CA-01) ; impossible pour le dernier super-administrateur ou pour soi-même (CA-13) |
| Impersonation | bandeau visible, retour possible, interdite sur un super-administrateur |

CA vérifiés : CA-01, CA-04, CA-11, CA-12, CA-13, CA-14, CA-15, CA-16, CA-27.

### LIV-5 — Rôles et audit (étape M)

| Vérification | Résultat attendu |
|---|---|
| Créer un rôle, cocher des droits avec leur portée, lire « En clair » | phrases cohérentes avec les cases cochées |
| Dupliquer, copier depuis un rôle, comparer deux rôles | différences de droits et de portées mises en évidence (CA-19) |
| Supprimer un rôle attribué | refus, avec le nombre d'utilisateurs et d'équipes concernés (CA-17) |
| Journal d'audit : filtrer, ouvrir un détail, exporter | avant/après lisibles, secrets masqués ; CSV identique à l'écran (CA-21) |
| Onglet Activité d'une fiche | les actions de LIV-4 y figurent |

CA vérifiés : CA-17, CA-19, CA-21.

### LIV-6 — Paramètres (étape N)

| Vérification | Résultat attendu |
|---|---|
| Modifier un paramètre puis quitter la page | M70 ; « Annuler » rétablit les valeurs (CA-07) |
| Désactiver une valeur de référentiel utilisée | pas de « Supprimer », code grisé, valeur toujours visible sur les fiches existantes (CA-08) |
| Champ personnalisé réservé à un rôle | invisible à l'écran **et** absent de la réponse serveur pour les autres (CA-09) |
| Configurer le SMTP (driver log) et tester | M89 en succès ; SMS, Teams et Slack écrivent dans `channel_outbox` |
| Créer une clé API, fermer la modale, rouvrir | le secret n'est plus jamais affiché (CA-10) ; un appel avec la clé fonctionne, puis échoue après révocation |
| Webhook vers une URL de test | appel signé, tentatives visibles |
| S74 : placer un module en 2ᵉ position (au clavier avec ↑ ↓), enregistrer, se connecter avec un compte qui y a droit puis avec un compte qui n'y a pas droit | 2ᵉ place de la barre pour le premier, module suivant à sa place pour le second (CA-28) |

CA vérifiés : CA-07, CA-08, CA-09, CA-10, CA-28.

### LIV-7 — Transverses et finitions web (étape O)

| Vérification | Résultat attendu |
|---|---|
| Tableau de bord : cliquer chaque carte | arrive sur la bonne liste filtrée |
| S79 : ajouter un widget à l'accueil admin, enregistrer ; ouvrir avec un admin sans son droit ; désactiver son module ; faire échouer sa source | visible pour l'un, absent pour l'autre, retiré sans erreur, état d'erreur isolé (CA-29) |
| Compte sans droit qui ouvre `/admin/roles` | E05, demande d'accès, notification à l'administrateur, traitement depuis S43 |
| `Ctrl+K` | palette, navigation vers un écran et un utilisateur |
| 10 000 utilisateurs de démonstration (seeder dédié) | liste en moins de 500 ms côté serveur (NFR-01) |
| Revue complète FR/EN et sombre/clair de toutes les pages web | CA-23 et CA-25 sur l'ensemble du web |
| Script de couverture | 0 erreur |

CA vérifiés : CA-23, CA-25 (complets pour le web), CA-29.

### LIV-8 — Mobile et clôture de la v1 (étape P)

**Entrée** : TM-05 maquetté ; T8-01 validée (écran de démonstration Uniwind sur l'émulateur).

| Vérification | Résultat attendu |
|---|---|
| `bunx expo run:android` | l'app s'installe sur l'émulateur |
| Connexion par numéro et mot de passe, puis 2FA | conforme à MS01 et MS02 ; numéro inconnu, compte sans numéro et mauvais mot de passe donnent le même message ; numéro saisi sans indicatif retrouvé avec +225 (CA-31) |
| Connexion Google (si des identifiants de test sont fournis) | retour dans l'app par `nitro://auth` |
| Fermer l'app, la rouvrir ; se déconnecter | toujours connecté ; après la déconnexion, le jeton est refusé par l'API (CA-26) |
| Accueil MS10 et barre d'onglets | notifications non lues et sécurité du compte ; onglets Accueil, Notifications, Moi venus de `navigation` ; aucun écran d'annuaire |
| Thème et langue | mêmes jetons et mêmes traductions que le web |
| Retrait du blog (T8-05) | plus aucune route `/blog` ni `/admin/blog`, plus de droit `blog.*` ; `cargo test` vert |
| **Clôture** : `bun scripts/couverture.ts --strict` | 0 erreur : chaque CA a un test marqué `couvre:` |

CA vérifiés : CA-26 et, par le script en mode strict, l'ensemble des CA.

## 4. Journal des points d'arrêt

À remplir à chaque « vérifie LIV-n ». Une ligne sans date de validation bloque la livraison suivante (règle 2).

| Livraison | Construite le | Vérifiée le | Résultat | Réserves / reports |
|---|---|---|---|---|
| LIV-0 | 2026-12-19 (T0-03, T0-04, puis T0-02) | 2026-12-19 | **OK** : G et G2 vérifiées (6 migrations `ran`, 57 tests, 49 routes, contrats à jour), workspace Bun et `bun run dev` OK, couverture 0 erreur ; application contrôlée en HTTP (pages, sessions, API) | Aucune réserve. Note : T0-02 fait le 2026-12-19 après reconnexion de pen.dev : 03, 04, 05 rapprochés, D-085 à D-092 décidées, maquette corrigée (boutons, vouvoiement, topbar, action « Désactiver »), jetons reportés dans `theme.css` ; D-093 et D-094 en attente. Écart : `ARCHITECTURE.md` gardé avec un bandeau « historique » plutôt que réduit à un renvoi, pour conserver l'analyse des références (§1, §2) |
| LIV-1 | | | | |
| LIV-2 | | | | |
| LIV-3 | | | | |
| LIV-4 | | | | |
| LIV-5 | | | | |
| LIV-6 | | | | |
| LIV-7 | | | | |
| LIV-8 | | | | |

## 5. Ce qui change dans les fichiers existants

| Fichier | Changement | Quand |
|---|---|---|
| `SETUP.md` | une étape par livraison (H à P), cochée après vérification ; la section « Étapes suivantes » renvoie vers ce document | à chaque livraison |
| `ARCHITECTURE.md` | remplacé par 02 : réduit à un renvoi vers `docs/02_TRD_NITRO.md` | LIV-0 |
| `apps/backend/package-lock.json` | supprimé (D-060) | LIV-0 |
| Pages React | supprimées après le portage | LIV-1 |
| `src/modules/*/routes.rs` | remplacé par `routes/{site,app,api}.rs` (D-095) | LIV-1 |
| `src/bootstrap/routes/api.rs` | `/api/version` part dans `core` ; ne restent que les 404 | LIV-1 |
| module `blog` | supprimé (D-098) | LIV-8 |

## 6. Décisions introduites par ce document

Aucune. Les règles du §1 appliquent D-002 et D-003.
