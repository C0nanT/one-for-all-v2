import '../css/app.css';
import { createInertiaApp, router } from '@inertiajs/react';

import Toaster from '@/shared/components/Toaster';
import AppLayout from '@/shared/layouts/AppLayout';

const pagesWithoutMenu = ['Login', 'Error'];

void createInertiaApp({
    serverHead: true,
    layout: (name) => (pagesWithoutMenu.includes(name) ? undefined : AppLayout),
    withApp: (app) => (
        <>
            {app}
            <Toaster />
        </>
    ),
    progress: {
        color: 'var(--primary)',
    },
});

if (import.meta.env.DEV && typeof document !== 'undefined') {
    document.addEventListener('laravel:restarted', (event) => {
        event.preventDefault();
        router.reload();
    });
}
