// Barres de défilement fines qui n'apparaissent que pendant le défilement : la classe
// `is-scrolling` est posée sur l'élément qui défile (la page ou une liste), puis retirée après
// un délai sans défilement. Le style vit dans la feuille de l'app (shell.css).

export const SCROLLING_CLASS = 'is-scrolling';

/** Délai, en millisecondes, avant que la barre ne disparaisse. */
export const SCROLLBAR_HIDE_DELAY = 800;

/** Branche le comportement sur tout le document ; renvoie la fonction qui le débranche. */
export function autoHideScrollbars(doc: Document = document, delay = SCROLLBAR_HIDE_DELAY): () => void {
    const timers = new Map<Element, ReturnType<typeof setTimeout>>();

    const onScroll = (event: Event) => {
        // Le défilement de la page arrive sur le document lui-même.
        const target = event.target === doc ? doc.documentElement : event.target;

        if (!(target instanceof doc.defaultView!.Element)) {
            return;
        }

        target.classList.add(SCROLLING_CLASS);
        clearTimeout(timers.get(target));
        timers.set(
            target,
            setTimeout(() => {
                target.classList.remove(SCROLLING_CLASS);
                timers.delete(target);
            }, delay),
        );
    };

    // Le défilement ne remonte pas : la capture l'attrape pour chaque élément de la page.
    doc.addEventListener('scroll', onScroll, { capture: true, passive: true });

    return () => {
        doc.removeEventListener('scroll', onScroll, { capture: true });
        timers.forEach((timer, element) => {
            clearTimeout(timer);
            element.classList.remove(SCROLLING_CLASS);
        });
        timers.clear();
    };
}
