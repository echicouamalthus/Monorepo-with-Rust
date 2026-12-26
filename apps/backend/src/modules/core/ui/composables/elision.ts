/**
 * « en tant qu'Ibrahim » / « en tant que Kofi » : en français, `que` s'élide devant une voyelle
 * ou un h muet. Les phrases portent `{who}` à la place de « que {name} » ; en anglais, le nom seul.
 */
export function asWho(locale: string, name: string): string {
    if (!locale.startsWith('fr')) return name;
    return /^[aeiouyhàâäéèêëîïôöûüAEIOUYHÀÂÉÈÊÎÏÔÛ]/.test(name) ? `qu'${name}` : `que ${name}`;
}
