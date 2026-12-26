# 04 — Brief UX/UI · Nitro

| Champ | Valeur |
|---|---|
| Version | 0.6 |
| Date | 2026-12-19 |
| Statut | **Validé** par le porteur le 2026-12-19 · v0.3 : valeurs relevées dans la maquette le 2026-12-19 (§12) ; D-093 *Décidé* le 2026-12-20 · v0.4 : coque de D-096, gabarit d'authentification (§3.3) · v0.5 : ordre personnel de la barre (D-099) · v0.6 : ordre dans S74 et widgets S79 (D-100, D-101) |
| Dépend de | 03 (écrans), 02 §5.5 (thèmes, `@app/tokens`), 07 (D-018, D-037, D-042, D-064) |
| Préséance | Le registre 07 fait foi (D-001). **La maquette fait foi sur l'apparence** ; ce document fait foi sur les règles de comportement et sur les noms des jetons et des composants. |

**Source.** Historique de construction du design system (pages 00 Tokens à 04 Templates, étapes admin 1 à 8, plan « remarques »). La maquette n'a pas pu être lue par l'outil le 2026-12-19. Les valeurs exactes non connues sont donc signalées et seront relevées.

---

## 1. Intention

Nitro est un outil d'administration utilisé longtemps, souvent chaque jour. L'interface doit être **calme, dense sans être chargée, et sûre** : on doit voir ce qu'une action va changer avant de la faire.

| Principe | Traduction concrète |
|---|---|
| **Un seul accent** | Le rouge de la marque signale l'action principale et la sélection, rien d'autre. Les statuts utilisent les couleurs sémantiques, **jamais le rouge de la marque** (un « suspendu » est en `danger`, pas en `accent`). |
| **Surfaces plutôt que traits** | Cartes anthracite arrondies sur fond presque noir, pilules, peu de bordures. Inspiration « Zona Pro », sans la copier. |
| **Aucune action décorative** (D-042) | Chaque bouton, lien ou icône mène quelque part (inventaire de 03 §7). Une icône sans libellé a une infobulle. |
| **La gravité se voit** | Plus une action est irréversible, plus sa confirmation demande d'effort (§5.3). |
| **Deux thèmes égaux** (D-037) | Le sombre est le thème par défaut, le clair n'est pas une version dégradée. Chaque écran est vérifié dans les deux (CA-25). |
| **Comprendre les droits** | Les droits sont toujours expliqués en clair (panneau « En clair », origine d'un droit hérité). |

## 2. Jetons de design

La source unique est `packages/tokens/theme.css` (D-064), qui déclare les variables Tailwind 4 (`@theme`) utilisées par Vue et par Uniwind. Les noms ci-dessous sont **les noms de code**. Les valeurs viennent de la page `00 · Tokens` de la maquette.

### 2.1 Couleurs

| Jeton | Rôle | Sombre | Clair |
|---|---|---|---|
| `bg` | fond de page | `#080808` | `#F1F1F1` |
| `surface` | cartes, barre latérale | `#161616` | `#FFFFFF` |
| `surface-raised` | éléments posés sur une carte (barre d'actions groupées, menus) | `#222222` | `#ECECEC` |
| `border` | séparateurs discrets | `#2C2C2C` | `#E2E2E2` |
| `text-primary` | texte principal | `#FFFFFF` | `#080808` |
| `text-muted` | texte secondaire, libellés, éléments désactivés (la maquette n'a pas de niveau intermédiaire) | `#9B9B9B` | `#6A6A6A` |
| `inverse`, `on-inverse` | infobulles, pilule sélectionnée | `#FFFFFF` / `#080808` | `#080808` / `#FFFFFF` |
| `neutral-strong`, `neutral-soft` | avatars à initiales, pastilles neutres | `#4E4E4E` / `#D4D4D4` | `#BDBDBD` / `#4E4E4E` |
| `brand` | logo, couleur fixe de la marque | `#FF1616` | `#FF1616` |
| `accent` | indicateur de sélection, grandes surfaces, focus | `#FF1616` | `#F01010` |
| `accent-strong` | **fond des boutons primaires** (texte `on-accent` blanc) | `#D40F0F` | `#D40F0F` |
| `accent-text` | texte et liens en rouge | `#FF4D4D` | `#D40F0F` |
| `accent-soft` | fond léger d'un élément sélectionné | `#FF161624` | `#F010101A` |
| `success`, `success-soft` | actif, réussi | `#2BD67B`, `#2BD67B1F` | `#0A7A40`, `#0A7A4014` (D-093) |
| `warning`, `warning-soft` | en attente, sans 2FA | `#FFB547`, `#FFB5471F` | `#9E5E00`, `#9E5E0014` (D-093) |
| `danger`, `danger-soft` | suspendu, désactivé, erreur, action destructrice | `#FF4D4D`, `#FF4D4D1F` | `#D61919`, `#D6191914` (D-108) |
| `overlay` | voile derrière une modale | [non déclaré en variable dans la maquette ; repris du clair] | `#0B0B0F66` |

**Contraste de l'accent (calculé selon WCAG 2.1)** :

| Combinaison | Rapport | AA texte normal (4,5) |
|---|---|---|
| `#FF1616` sur `#080808` | 5,13 | ✔ |
| `#FF1616` sur `#1A1A1A` (anthracite type) | 4,46 | ✘ de peu |
| `#FF1616` sur blanc | 3,90 | ✘ |
| blanc sur `#FF1616` (bouton) | 3,90 | ✘ |
| blanc sur `#D40F0F` | 5,42 | ✔ |
| `#D40F0F` sur blanc | 5,42 | ✔ |
| `#FF4D4D` sur `#080808` | 6,12 | ✔ |
| `#FF1616` sur `#161616` (surface sombre) | 4,63 | ✔ |
| blanc sur `#F01010` (accent clair) | 4,39 | ✘ |
| `#9B9B9B` sur `#161616` · `#6A6A6A` sur `#F1F1F1` | 6,51 · 4,79 | ✔ |
| `#D61919` sur `#F1F1F1` | 4,63 | ✔ (D-108) |
| `#0A7A40` sur blanc · sur `#F1F1F1` · sur son fond `success-soft` posé sur blanc | 5,43 · 4,80 · 4,86 | ✔ (D-093) |
| `#9E5E00` sur blanc · sur `#F1F1F1` · sur son fond `warning-soft` posé sur blanc | 5,18 · 4,59 · 4,66 | ✔ (D-093) ; un badge ou un message `soft` se pose sur une carte (`surface`), pas directement sur le fond de page `#F1F1F1` (4,33 et 4,15) |
| `#D61919` sur son fond `danger-soft` posé sur blanc | 4,60 | ✔ (D-108 ; `#D91A1A` de la maquette d'origine : 4,49) |

Conséquence : `#FF1616` reste la couleur de la marque (logo, indicateurs, grandes surfaces, anneau de focus, où le seuil est de 3:1). En revanche, **un texte blanc sur fond `#FF1616` ou un texte `#FF1616` sur fond clair ne passe pas le seuil**. D'où les deux jetons dérivés `accent-strong` et `accent-text` (D-070). La maquette utilisait blanc sur `accent` pour ses boutons : le composant « Button / primary » a été corrigé le 2026-12-19 et prend `accent-strong`. Les couleurs `success` et `warning` du clair restent sous le seuil pour un texte de 12 à 13 px : D-093 propose de les foncer.

### 2.2 Typographie

Police **Urbanist** (Google Fonts, licence OFL), chargée localement : `@fontsource/urbanist` sur le web, `expo-font` sur le mobile. Pour les nombres en colonne, on active les chiffres tabulaires (`font-variant-numeric: tabular-nums`).

| Jeton | Usage | Taille / interligne / graisse |
|---|---|---|
| `display` | grands chiffres des cartes d'indicateurs | 48 px, graisse 600 |
| `h1` | titre de page (Page Header) | 32 px, graisse 600 |
| `h2` | titre de section (Settings Section, carte) | 24 px, graisse 500 |
| `h3` | titre de carte, de modale | 18 px, graisse 600 |
| `body` | texte courant, cellules de tableau | 14 px, graisse 400 |
| `label` | libellés de champ, en-têtes de colonne | 13 px, graisse 500 |
| `caption` | aides, horodatages | 12 px, graisse 400 |

Interligne : celui de la maquette, à reprendre composant par composant en T1-02 (environ 1,4 pour le texte courant).

### 2.3 Espacement, rayons, élévation, mouvement

| Famille | Jetons |
|---|---|
| Espacement | grille de 4 px : `space-1` 4 · `space-2` 8 · `space-3` 12 · `space-4` 16 · `space-6` 24 · `space-8` 32 (échelle Tailwind par défaut) |
| Rayons | `radius-sm` 8 px · `radius-control` **12 px** (champs, boutons) · `radius-md` 16 px · `radius-card` **24 px** (`radius-lg` dans la maquette) · `radius-pill` 999 px (pilules, badges, onglets) |
| Élévation | cartes sans ombre en sombre (contraste par la surface) ; ombre douce en clair (celle des composants de la maquette, reprise en T1-02) ; modales au-dessus du voile `overlay` |
| Couches (`z-index`) | contenu 0 · barre latérale 10 · topbar 20 · barres flottantes (Save Bar, actions groupées) 30 · menus et infobulles 40 · modales 50 · notifications éphémères 60 |
| Mouvement | 150 ms pour les survols et les menus, 200 ms pour les modales et les panneaux, courbe `ease-out`. Tout mouvement est coupé si `prefers-reduced-motion` est actif. |

## 3. Mise en page

### 3.1 Coque admin (Templates de la maquette)

```text
┌──────┬────────────────────────────────────────────────────────────┐
│ ◉    │ Topbar : recherche M03 · FR/EN · cloche M02 · avatar M01     │
│ 🏠   ├────────────────────────────────────────────────────────────┤
│──────│ Page Header : fil d'Ariane · titre · slot Actions            │
│ ▣    │ [Onglet 1] [Onglet 2] [Onglet 3]   ← sous-pages du module     │
│ ▣    │ ┌────────────────────────────────────────────────────────┐ │
│ ▣    │ │ contenu selon le gabarit                               │ │
│ ▣    │ │                                                        │ │
│ ▣    │ └────────────────────────────────────────────────────────┘ │
│──────│ [Save Bar / Bulk Action Bar flottante en bas]              │
│ ⋯    │                                                            │
└──────┴────────────────────────────────────────────────────────────┘
72 px : Accueil fixe · 5 places (modules les plus récents) · ⋯ fixe (M07)
```

**Barre latérale (D-094, D-096)** : icônes de 20 px dans des cibles de 44 × 44 px, une infobulle par icône (M04). L'entrée active a le fond `inverse` et l'icône en `on-inverse` (comme dans la maquette) ; la page ouverte d'un module rangé sous ⋯ allume ⋯ de la même façon. M07 est un menu flottant (surface `surface-raised`, rayon 16) ancré à ⋯, une ligne par module (icône + libellé), fermé par `Échap` ou un clic à l'extérieur.

**Ordre de la barre (D-100) dans S74** : chaque ligne de module a une poignée (`grip-vertical`, `text-muted`), son rang (1 à 5) et des boutons ↑ ↓ ; deux intertitres en `text-muted` majuscules (« Dans la barre · 5 au plus », « Sous ⋯ · Autres modules ») se replacent après la 5ᵉ ligne active ; les modules désactivés sont en bas, sans poignée. À gauche, un aperçu de la barre (72 px, `surface`, rayon 24) se met à jour pendant le glisser ; un trait `accent` de 2 px marque la place de dépôt. Enregistrement par la barre E70.

**Widgets de l'accueil (D-101) dans S79** : grille de 4 colonnes (gouttière 16), chaque widget en carte `surface` rayon 24 avec poignée, sélecteur de taille (1, 2, 4) et ✕ au survol ; le catalogue à droite (320 px) liste les widgets par module avec leur taille par défaut ; un widget déjà placé porte ✓, un widget d'un module inactif est grisé avec l'icône `ban`. Un sélecteur segmenté en tête choisit la zone (Administration / Espace membre). À l'accueil, un widget en chargement montre `Skeleton Row`, en erreur un petit état E04 avec « Réessayer ». Trois apparences seulement (D-102) : Indicateur = `KPI Card`, Liste = carte « À traiter » / « Activité récente », Barres = « Utilisateurs par rôle » / « Connexions ». Dans S79, les widgets Stock, Tâches et RH illustrent des modules futurs ; le catalogue v1 a les 8 widgets du socle plus « Mes raccourcis » (D-103), qui reprend l'apparence Liste avec une icône de module dans un rond `accent-soft` et un chevron.

| Gabarit (maquette) | Écrans | Structure |
|---|---|---|
| `Templates/Settings` | S70 à S78 | sous-navigation des paramètres à gauche, Settings Sections empilées, Save Bar |
| `Templates/List` | S20, S27, S30, S40, S43, S50 | en-tête avec actions, filtres en pilules, tableau ou grille, pagination |
| `Templates/Detail` | S21 à S24, S28, S60 (fiche appliquée à soi, D-087), S31, S41, S42 | en-tête d'entité (User Header), onglets, cartes |
| `Templates/Modal` | toutes les Mxx | Form Modal ou Confirm Dialog |

### 3.2 Points de rupture

L'administration web est conçue **d'abord pour l'ordinateur** (D-073) :

| Largeur | Comportement |
|---|---|
| ≥ 1280 px | barre latérale de 72 px (D-094) ; contenu sur toute la largeur restante |
| 1024 à 1279 px | même barre de 72 px ; les tableaux masquent leurs colonnes secondaires |
| 768 à 1023 px | barre latérale en tiroir ; les tableaux défilent horizontalement, première colonne figée |
| < 768 px | consultation possible mais non optimisée ; l'usage sur téléphone passe par l'app mobile (D-054) |

Les écrans de la zone site (S00 à S06) sont, eux, entièrement adaptés à toutes les largeurs. Mon profil (S60) suit la fiche utilisateur.

### 3.3 Gabarit de la zone site (vitrine et authentification)

```text
1440 × 960
┌──────────────────────────────┬─────────────────────────────────────┐
│          ◉ Nitro             │  panneau de marque, fond              │
│  ┌────────────────────────┐  │  accent-strong (texte blanc 5,4:1)    │
│  │ Titre (h1)             │  │  Titre display, phrase d'accroche     │
│  │ Sous-titre (muted)     │  │  aperçu de vrais composants           │
│  │ Champs, aides, erreurs │  │  (cartes chiffrées du tableau de bord)│
│  │ [ Bouton primaire ]    │  │  aucun élément cliquable (D-042)      │
│  │ ─── ou ───             │  │                                       │
│  │ [Google] [Microsoft]   │  │                                       │
│  └────────────────────────┘  │                                       │
└──────────────────────────────┴─────────────────────────────────────┘
Carte du formulaire : surface, rayon 24, 400 px de large. Panneau : rayon 24, marge 24.
Sous 1024 px : le panneau disparaît. Pas de lien d'inscription (D-033) : « Pas de compte ?
Demandez une invitation à votre administrateur. »
```

## 4. Composants

Correspondance entre la maquette (atomic design, D-018) et le code. Côté Vue, les composants de base vivent dans le paquet `packages/ui` (`@app/ui`, D-107) et sont construits sur Reka UI ; les composants assemblés vivent dans `core/ui` ou dans le module concerné. La colonne mobile indique ce qui est repris dans `apps/mobile`.

### 4.1 Atomes

| Maquette | Vue | Mobile | Variantes et états |
|---|---|---|---|
| `Atoms/Button` | `BaseButton` | `Button` | primaire, secondaire, fantôme, **danger** ; tailles sm / md ; états survol, focus, désactivé, chargement |
| `Atoms/Icon Button` | `BaseIconButton` | `IconButton` | infobulle obligatoire sur le web, `accessibilityLabel` obligatoire sur le mobile |
| `Atoms/Input`, `Textarea`, `Select`, `Checkbox`, `Radio`, `Switch` (board « Atoms · Formulaires ») | `BaseInput`… | `Input`, `Switch` | normal, focus, erreur (message sous le champ), désactivé, lecture seule ; fond `surface-raised`, bord `border`, focus `inverse` et erreur `danger` en 1,5 px (T1-08) |
| `Atoms/Badge` / pilule de statut | `BaseBadge` | `Badge` | neutre, success, warning, danger, accent (sélection uniquement) |
| `Atoms/Avatar` | `BaseAvatar` | `Avatar` | image ou initiales ; tailles |
| `Atoms/Tooltip Label` | `BaseTooltip` | — (libellé visible à la place) | — |

Écarts volontaires avec la maquette, tous pour tenir les seuils du §7 (relevés en T1-02) :

- **Toggle éteint** : rail bordé `text-muted` et pouce `text-muted`, au lieu d'un pouce blanc sur rail `neutral-strong`. En clair, blanc sur `#BDBDBD` ne donne que 1,9:1.
- **Case et radio décochées** : bord `text-muted`. `neutral-strong` ne donne que 2,1:1 sur `surface` en sombre.
- **Bouton danger** : texte `on-inverse` sur `danger`, foncé en sombre et blanc en clair. Le blanc sur `#FF4D4D` de la maquette ne donne que 3,0:1.
- **KPI Card accent** : fond `accent-strong`. Sur `accent`, le titre et la tendance (12 à 14 px) tombent à 3,9:1.
- **Champs** (Text Input, Select) : un libellé au-dessus, relié au champ, et l'aide ou l'erreur en dessous (`BaseField`). La maquette ne dessine que le champ.
- **Pagination** (T1-08) : une seule page sautée s'affiche en numéro plutôt qu'en ellipse (1 2 3 4 5, et 1 2 3 … 6) ; la maquette dessine « 1 2 3 … 5 ».
- **Séparateur du fil d'Ariane** : chevron `neutral-strong` comme la maquette, sous 3:1 mais décoratif (masqué aux lecteurs d'écran, la liste porte la structure).

### 4.2 Molécules

| Maquette | Vue | Mobile | Rôle |
|---|---|---|---|
| `Molecules/Setting Row` (slot « Control ») | `SettingRow` | — | libellé, aide, contrôle à droite |
| `Molecules/Permission Row` | `PermissionRow` | — | un droit, sa case et son choix de portée |
| `Molecules/Team Card` | `TeamCard` | `TeamCard` | équipe en vue grille |
| `Molecules/Skeleton Row` | `SkeletonRow` | `SkeletonRow` | état E02 |
| `Molecules/View Switch` | `ViewSwitch` | — | grille / liste |
| `Molecules/User Dropdown` | `UserMenu` (M01) | — | menu utilisateur |
| KPI Card | `KpiCard` | — | indicateur du tableau de bord, cliquable (03 §7) |
| `Molecules/Search Field` | `SearchField` | — | pilule de recherche, raccourci facultatif (T1-08) |
| `Molecules/Breadcrumb` | `Breadcrumb` | — | fil « Module › Onglet › Fiche », sur les sous-pages seulement (T1-08) |
| `Molecules/Tabs Bar`, `Tab` | `TabsBar` | — | onglets du module, venus de `navigation` (T1-08) |
| `Molecules/User Cell` | `UserCell` | — | avatar, nom, e-mail (T1-08) |
| `Molecules/Role Tag` | `RoleTag` | — | rôle, cadenas pour un rôle système (T1-08) |
| `Molecules/Menu` (M20) | `ActionMenu` + `ActionMenuItem` | — | menu ⋯ d'une ligne ; entrées en slot, `danger` en rouge (T1-08) |
| `Molecules/Pagination`, `Page Button` | `PaginationBar` (+ `core` `Pagination` pour `PageOf<T>`) | — | rang et pages numérotées envoyés par le serveur (`from`, `to`, `links`) (T1-08) |
| `Molecules/Empty State` | `EmptyState` | — | liste vide ou sans résultat, action « Réinitialiser » en slot (T1-08) |
| `Molecules/File Dropzone` | `FileDropzone` | — | dépôt de fichier : vide (glisser ou parcourir) puis rempli (aperçu, Remplacer, Retirer) ; n'envoie rien, la page fait l'envoi (T1-08) |
| `Molecules/Toast` | `BaseToast` | — | message de retour en haut à droite, fermé au bout de 6 s (T1-08) |

### 4.3 Organismes

| Maquette | Vue | Écrans |
|---|---|---|
| `Organisms/Sidebar`, `Organisms/Topbar` | `ShellLayout` | coque |
| `Organisms/Page Header` (slot Actions) | `PageHeader` (posé par `ShellLayout`) | toutes les pages |
| `Organisms/Settings Nav`, `Settings Section` | `SettingsNav`, `SettingsSection` | S70 à S78 |
| `Organisms/Save Bar` | `SaveBar` | E70 |
| `Organisms/Bulk Action Bar` | `BulkActionBar` | M29 |
| `Organisms/Users Table`, `Roles Table`, `Audit Table` | `TableCard` + `tableClasses`, colonnes écrites par l'écran | S20, S40, S50, listes du blog |
| `Organisms/User Header` | `UserHeader` | S21 à S24 |
| `Organisms/Permission Matrix` | `PermissionMatrix` | S41, S42 |
| `Organisms/Invite Modal`, `Form Modal` | `FormModal` | Mxx de formulaire |
| `Organisms/Confirm Dialog` | `ConfirmDialog` (+ `core` `ConfirmAction` qui envoie la requête) | M43, impersonation, publication |
| `Organisms/Notifications Panel` | `NotificationsPanel` | M02 |
| `Organisms/Command Palette` | `CommandPalette` | M03 |
| Users Tabs | `TabsBar` | S20 / S30, S21 à S24 |

Pas encore construits (T1-08), faute d'écran qui en ait besoin : `SaveBar` et `FormModal` (« Nouveau rôle » reste une page), la recherche globale et la cloche de la topbar, les KPI, statuts, équipes et invitations des listes. Ils arrivent avec leur livraison (D-042).

Règle : **un composant de base ne contient ni texte en dur ni appel serveur**. Les textes arrivent en props, sous forme de clés déjà traduites (NFR-04).

## 5. Règles d'interaction

### 5.1 Actions

- **Un seul bouton primaire par vue** (en-tête de page ou pied de modale). Les autres sont secondaires ou fantômes.
- Les actions destructrices utilisent la variante `danger` et ne sont jamais primaires dans une page ; elles peuvent l'être dans leur propre modale de confirmation.
- Une action absente de mes droits est **masquée**, pas désactivée (FR-106). Exception : une action possible en général mais impossible ici est désactivée avec une infobulle qui explique pourquoi, par exemple « Rôle hérité de l'équipe Finance » (CA-12).

### 5.2 Formulaires

- Libellé au-dessus du champ ; aide sous le champ ; astérisque et texte « obligatoire » lu par les lecteurs d'écran.
- Validation côté client au départ du champ pour les formats simples ; **la validation serveur fait foi**, et ses erreurs (clés traduites) s'affichent sous les champs concernés.
- Pendant l'envoi, le bouton passe en état « chargement » et le double envoi est bloqué.
- En cas d'échec, la saisie est conservée (E03).

### 5.3 Confirmations graduées

| Niveau | Quand | Forme | Exemples |
|---|---|---|---|
| 0 | réversible et sans effet sur autrui | aucune, message flash | enregistrer un paramètre, réordonner |
| 1 | réversible mais touche quelqu'un | Confirm Dialog simple | retirer un membre, déconnecter les sessions, révoquer une invitation |
| 2 | effet fort ou justifié | Confirm Dialog avec champ obligatoire | suspendre (motif), désactiver des comptes (motif de départ), désactiver sa 2FA (mot de passe) |
| 3 | irréversible ou de grande portée | saisie du nom de l'objet (« Saisissez COMPTABLE pour confirmer ») | supprimer une équipe (D-041) ; supprimer un rôle non attribué ; révoquer une clé API |

### 5.4 Retours

- **Message flash** (notification éphémère en bas à droite, 5 s, fermable, annoncé par `aria-live`) après une action réussie (D-074).
- **Erreur d'enregistrement** : message persistant dans la page (E03), pas seulement éphémère.
- **Chargement** : lignes squelettes (E02) au-delà de 300 ms ; avant ce délai, rien ne s'affiche, pour éviter le clignotement.
- **Liste vide** (E01) : une phrase, puis l'action principale si l'utilisateur en a le droit.

### 5.5 Tableaux

- Tri sur les colonnes indiquées, pagination de 25 lignes par défaut (choix 25 / 50 / 100), filtres en pilules au-dessus.
- Cases de sélection : la barre d'actions groupées apparaît dès la première ligne sélectionnée et affiche le nombre de lignes.
- Clic sur une ligne : ouvre la fiche. Menu « ⋯ » en bout de ligne (M20).
- Les filtres sont gardés dans l'URL : on peut partager une vue filtrée et y revenir avec « Précédent ».

### 5.6 Modales et panneaux

Focus piégé dans la modale, `Échap` ferme (sauf pendant un envoi), le focus revient sur l'élément d'origine. Un clic sur le voile ferme seulement une modale sans saisie en cours. Le détail d'audit (S51) s'ouvre en panneau latéral avec sa propre URL.

### 5.7 Barre d'enregistrement (paramètres)

Elle apparaît dès la première modification (E70), indique le nombre de changements et propose « Annuler » et « Enregistrer ». Quitter la page avec des changements ouvre M70 (navigation Inertia et fermeture d'onglet).

### 5.8 Raccourcis

`Ctrl+K` ouvre la palette (M03) ; `Échap` ferme ; `/` place le curseur dans la recherche de la liste courante. Les raccourcis sont listés dans la palette.

## 6. Rédaction

- **Vouvoiement**, phrases courtes, aucun jargon technique dans l'interface (« droit », pas « capability ») (D-072).
- Un bouton commence par un verbe à l'infinitif : « Inviter », « Enregistrer », « Suspendre le compte ».
- Une confirmation dit ce qui va se passer et pour qui : « Kofi Diallo ne pourra plus se connecter. Ses 3 sessions seront fermées. »
- Un message d'erreur dit quoi faire : « Cette adresse a déjà un compte. Ouvrez sa fiche pour lui renvoyer un lien. »
- Clés de traduction : `<module>.<écran ou objet>.<élément>`, par exemple `users.suspend.reason_label` ou `validation.email.taken` (02 §5.4).
- Les noms propres et les données d'exemple de la maquette (Kofi Diallo, Mariam Traoré, Finance, Achats…) sont repris par les seeders de démonstration.

## 7. Accessibilité (NFR-03)

- Contraste AA dans les deux thèmes : texte ≥ 4,5:1, grands textes et composants ≥ 3:1. Les jetons du §2.1 sont vérifiés par un test qui calcule les rapports à partir de `theme.css` (`packages/tokens/contrast.test.ts`, `bun run test:tokens`), paire par paire, telles que les composants de `packages/ui` les affichent.
- Anneau de focus visible (`accent`, 2 px, décalé de 2 px) sur tout élément interactif. On ne supprime jamais `outline` sans le remplacer.
- Toute icône seule a un nom accessible (infobulle sur le web, `aria-label` / `accessibilityLabel`).
- L'information n'est jamais portée par la couleur seule : un statut a toujours un libellé.
- Cibles tactiles : 44 × 44 px minimum sur le mobile et sur les écrans d'authentification web.
- La langue de la page (`<html lang>`) suit la préférence FR/EN.

## 8. Thèmes

- Le sombre est la valeur par défaut. Le choix se fait dans le menu de l'avatar (M01) sur le web et dans les préférences (MS31) sur le mobile, où une option « système » suit Android (D-087).
- Les couleurs ne sont jamais écrites en dur dans un composant : on passe toujours par les jetons. Exception admise : la page Branding (S78), à couleurs fixes, comme dans la maquette.
- Les images (logo) existent en deux versions si nécessaire ; le logomark rouge fonctionne sur les deux fonds.

## 9. Iconographie

Une seule famille : **Lucide** (`lucide-vue-next` pour le web, `lucide-react-native` pour le mobile), trait de 1,5 à 2 px, tailles 16 / 20 / 24 (D-071). La maquette utilise déjà Lucide : les noms d'icônes se reprennent tels quels.

## 10. Adaptations mobiles (D-054, D-104)

- Navigation par onglets en bas : Accueil, Notifications, Moi (03 §8). Les onglets viennent du serveur (D-105) : un module pourra en ajouter un plus tard.
- Pas d'infobulle au survol : les icônes importantes ont un libellé visible.
- Listes en cartes plutôt qu'en tableaux ; tirer pour rafraîchir ; pagination continue.
- Les mêmes jetons, via Uniwind (`global.css` importe `@app/tokens/theme.css`).
- Aucun élément de gestionnaire ni action d'administration (D-104) : le mobile ne montre que le compte de l'utilisateur.

## 11. Décisions introduites par ce document

D-070 à D-074, validées le 2026-12-19 :

| Id | Objet |
|---|---|
| D-070 | Jetons dérivés de l'accent pour l'accessibilité : `accent-strong` `#D40F0F` (fond des boutons, texte blanc) et `accent-text` (`#FF4D4D` en sombre, `#D40F0F` en clair). `#FF1616` reste la couleur de la marque |
| D-071 | Icônes Lucide sur le web et le mobile |
| D-072 | Rédaction : vouvoiement, verbes à l'infinitif, pas de jargon technique |
| D-073 | Administration web conçue d'abord pour l'ordinateur ; points de rupture du §3.2 |
| D-074 | Messages flash éphémères (5 s) pour les succès, message persistant pour les erreurs ; squelettes après 300 ms |
| D-093 | *Décidé* : `success` `#0A7A40` et `warning` `#9E5E00` dans le thème clair (4,5:1 atteint) |
| D-094 | Barre latérale toujours réduite à 72 px (modifie D-073) ; contenu par D-096 |

## 12. Relevé dans la maquette (fait le 2026-12-19)

| Point | Résultat |
|---|---|
| Valeurs du §2 | relevées (variables de la maquette) et reportées dans `packages/tokens/theme.css` |
| Texte des boutons primaires | blanc sur `accent` (4,39:1 en clair) : composant corrigé en `accent-strong` (D-070) |
| Atomes et variantes | `Button / primary · secondary · ghost` ; libellés par défaut corrigés (« Enregistrer », « Annuler ») |
| Barre latérale | 72 px, toujours réduite (D-094) ; Accueil + 5 places + ⋯ (D-096) |
| Icônes | Lucide |
| Rédaction | textes passés au vouvoiement (D-072), « Tape … » devenu « Saisissez … » |
| Reste ouvert | voile `overlay` du sombre non déclaré en variable |
