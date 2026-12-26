/** Une option venue du serveur (référentiel, filtre, portée) : jamais écrite dans le composant (D-105). */
export type Option = {
    value: string;
    label: string;
    disabled?: boolean;
    description?: string;
    /** Icône Lucide devant le libellé (portée : user, users, globe). */
    icon?: string;
    /** `accent` : l'option choisie teinte le champ (portée « Tout », la plus large). */
    tone?: 'accent';
    /** Pastille après le libellé dans la liste (« Bientôt » : visible, pas encore disponible). */
    badge?: string;
};

/** Un choix d'affichage avec son icône Lucide ; `label` nomme l'icône (infobulle). */
export type IconOption = { value: string; label: string; icon: string };
