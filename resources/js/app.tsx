import { createInertiaApp, router } from '@inertiajs/react';

import { releaseReloadStreamsOnPageHide } from './dev-reload';

if (import.meta.env.DEV && typeof window !== 'undefined') releaseReloadStreamsOnPageHide();

void createInertiaApp({
    serverHead: true,
    progress: {
        color: '#E43717',
    },
});

if (import.meta.env.DEV && typeof document !== 'undefined') {
    document.addEventListener('laravel:restarted', (event) => {
        event.preventDefault();
        router.reload();
    });
}
