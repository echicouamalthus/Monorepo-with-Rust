import { afterEach, beforeEach, describe, expect, it, vi } from 'vite-plus/test';

import { SCROLLING_CLASS, autoHideScrollbars } from '../src/scrollbars';

describe('autoHideScrollbars', () => {
    let stop: () => void;

    beforeEach(() => {
        vi.useFakeTimers();
        stop = autoHideScrollbars(document, 800);
    });

    afterEach(() => {
        stop();
        vi.useRealTimers();
        document.body.innerHTML = '';
    });

    it('montre la barre de la page pendant le défilement puis la cache', () => {
        document.dispatchEvent(new Event('scroll'));
        expect(document.documentElement.classList.contains(SCROLLING_CLASS)).toBe(true);

        vi.advanceTimersByTime(800);
        expect(document.documentElement.classList.contains(SCROLLING_CLASS)).toBe(false);
    });

    it("marque seulement la liste qui défile, et repousse l'effacement tant qu'elle défile", () => {
        const list = document.createElement('div');
        document.body.append(list);

        list.dispatchEvent(new Event('scroll'));
        vi.advanceTimersByTime(500);
        list.dispatchEvent(new Event('scroll'));
        vi.advanceTimersByTime(500);

        expect(list.classList.contains(SCROLLING_CLASS)).toBe(true);
        expect(document.documentElement.classList.contains(SCROLLING_CLASS)).toBe(false);

        vi.advanceTimersByTime(300);
        expect(list.classList.contains(SCROLLING_CLASS)).toBe(false);
    });

    it('débranché, ne réagit plus et retire les classes en cours', () => {
        const list = document.createElement('div');
        document.body.append(list);
        list.dispatchEvent(new Event('scroll'));

        stop();
        expect(list.classList.contains(SCROLLING_CLASS)).toBe(false);

        list.dispatchEvent(new Event('scroll'));
        expect(list.classList.contains(SCROLLING_CLASS)).toBe(false);
    });
});
