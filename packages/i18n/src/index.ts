// Traductions partagées (D-036, D-064), organisées par module : `<module>.<objet>.<élément>`.
// fr.json et en.json ont toujours exactement les mêmes clés (`bun run i18n`, docs/02 §5.4).
//
// Le serveur ne renvoie que des clés. Une clé peut porter des valeurs, encodées comme une
// requête d'URL : `users.user.created?name=Nina`, `core.validation.max_length?max=255`. Le
// message traduit les reprend entre accolades : « Utilisateur « {name} » créé. ».
import en from './en.json';
import fr from './fr.json';

export const messages = { fr, en } as const;

export type Locale = keyof typeof messages;

export type ServerMessage = { key: string; params: Record<string, string> };

/** Une clé suit `<module>.<objet>.<élément>` : au moins trois segments en minuscules. */
export const KEY = /^[a-z][a-z0-9_]*(\.[a-z0-9_]+){2,}$/;

/** Sépare la clé de ses valeurs. Un texte qui n'est pas une clé revient tel quel, sans valeurs. */
export function parseMessage(message: string): ServerMessage {
    const [key = '', query] = message.split(/\?(.*)/s);
    if (!KEY.test(key)) return { key: message, params: {} };
    return { key, params: Object.fromEntries(new URLSearchParams(query ?? '')) };
}

function lookup(locale: Locale, key: string): string | undefined {
    let node: unknown = messages[locale];
    for (const part of key.split('.')) {
        if (typeof node !== 'object' || node === null) return undefined;
        node = (node as Record<string, unknown>)[part];
    }
    return typeof node === 'string' ? node : undefined;
}

/**
 * Traduit un message du serveur sans vue-i18n (pages React jusqu'à T1-05, et mobile). Une clé
 * absente revient telle quelle : le test i18n empêche ce cas dans le code.
 */
export function translate(locale: Locale, message: string): string {
    const { key, params } = parseMessage(message);
    const text = lookup(locale, key) ?? lookup('fr', key);
    if (text === undefined) return message;
    return text.replace(/\{(\w+)\}/g, (whole, name: string) => params[name] ?? whole);
}
