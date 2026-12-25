import { useSyncExternalStore } from 'react';

// The first theme is set by the inline script in `resources/views/app.html`.
const listeners = new Set<() => void>();

function subscribe(listener: () => void) {
    listeners.add(listener);

    return () => listeners.delete(listener);
}

const isDark = () => document.documentElement.classList.contains('dark');

export function useTheme() {
    const dark = useSyncExternalStore(subscribe, isDark, () => false);

    function toggle() {
        document.documentElement.classList.toggle('dark', !dark);

        try {
            localStorage.setItem('theme', dark ? 'light' : 'dark');
        } catch {
            // Blocked storage only means the choice isn't remembered.
        }

        listeners.forEach((listener) => listener());
    }

    return { dark, toggle };
}
