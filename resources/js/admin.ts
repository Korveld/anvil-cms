import Alpine from 'alpinejs';
import htmx from 'htmx.org';

import { releaseReloadStreamsOnPageHide } from './dev-reload';

// Nothing here relies on hx-on or js: expressions, and refusing eval keeps the admin ready for a strict CSP...
htmx.config.allowEval = false;

if (import.meta.env.DEV) releaseReloadStreamsOnPageHide();

type Theme = 'system' | 'light' | 'dark';

const themes: Theme[] = ['system', 'light', 'dark'];

function storedTheme(): Theme {
    const theme = localStorage.getItem('theme');

    return themes.includes(theme as Theme) ? (theme as Theme) : 'system';
}

function applyTheme(theme: Theme): void {
    if (theme === 'system') {
        localStorage.removeItem('theme');
        delete document.documentElement.dataset.theme;
    } else {
        localStorage.setItem('theme', theme);
        document.documentElement.dataset.theme = theme;
    }
}

Alpine.data('themeSwitcher', () => ({
    theme: storedTheme(),

    choose(theme: Theme) {
        this.theme = theme;
        applyTheme(theme);
    },

    isActive(theme: Theme) {
        return this.theme === theme;
    },
}));

Alpine.data('confirmDialog', () => ({
    open() {
        (this.$refs.dialog as HTMLDialogElement).showModal();
    },

    close() {
        (this.$refs.dialog as HTMLDialogElement).close();
    },
}));

document.addEventListener('htmx:configRequest', (event) => {
    const token = document.querySelector<HTMLMetaElement>('meta[name="csrf-token"]')?.content;

    if (token) {
        (event as CustomEvent<{ headers: Record<string, string> }>).detail.headers['X-CSRF-TOKEN'] = token;
    }
});

window.Alpine = Alpine;
window.htmx = htmx;

Alpine.start();

declare global {
    interface Window {
        Alpine: typeof Alpine;
        htmx: typeof htmx;
    }
}
