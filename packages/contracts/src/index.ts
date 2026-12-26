// Contrats générés depuis Rust (`laravel contracts:export` dans apps/backend).
// Les aides écrites à la main viennent ici, jamais dans generated.ts.
export type * from './generated';

import type { Pages } from './generated';

/** Nom d'un composant Inertia déclaré par un module (`blog/posts/index`…). */
export type PageName = keyof Pages;

/** Les props d'une page : `PropsOf<'blog/posts/index'>`. */
export type PropsOf<K extends PageName> = Pages[K];

/**
 * L'état d'un formulaire `useForm` construit depuis un validator Rust : les champs
 * à défaut côté serde (`tag_ids?`, `remember?`) y sont toujours présents.
 */
export type FormState<T> = Required<T>;
