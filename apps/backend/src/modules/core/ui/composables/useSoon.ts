import { ref } from 'vue';

/** Un toast déjà traduit, avec un lien facultatif à la fin de sa description (E22 « Télécharger le rapport »). */
export interface Toast {
    title: string;
    description?: string;
    action?: { label: string; run: () => void };
    /** Un refus (fichier illisible…) : icône rouge. */
    variant?: 'success' | 'danger';
}

/** Le toast demandé par une page : une clé (« Bientôt ») ou un toast complet, lu par `ShellLayout`. */
export const notice = ref<string | Toast | null>(null);

/**
 * Un élément maquetté dont l'écran n'existe pas encore (D-116) : visible tel quel, son clic
 * annonce qu'il arrive dans un prochain lot.
 */
export function useSoon() {
    return () => showToast('core.shell.soon');
}

export function showToast(toast: string | Toast) {
    notice.value = null;
    queueMicrotask(() => (notice.value = toast));
}
