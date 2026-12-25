import { router } from '@inertiajs/react';

export interface Toast {
    id: number;
    type: 'success' | 'error';
    message: string;
}

const DURATION_IN_MS = 5000;

let toasts: Toast[] = [];
let lastId = 0;
const listeners = new Set<() => void>();

function publish(next: Toast[]) {
    toasts = next;
    listeners.forEach((listener) => listener());
}

export function dismissToast(id: number) {
    publish(toasts.filter((toast) => toast.id !== id));
}

/** Shows a temporary notice. Server actions use `inertia::flash("success" | "error", ..)` instead. */
export function toast(type: Toast['type'], message: string) {
    const id = ++lastId;

    publish([...toasts, { id, type, message }]);
    setTimeout(() => dismissToast(id), DURATION_IN_MS);
}

export function subscribeToToasts(listener: () => void) {
    listeners.add(listener);

    return () => listeners.delete(listener);
}

export const currentToasts = () => toasts;

// Registered when the module loads, so the flash of the first page isn't missed.
if (typeof document !== 'undefined') {
    router.on('flash', (event) => {
        for (const type of ['success', 'error'] as const) {
            const message = event.detail.flash[type];

            if (typeof message === 'string') {
                toast(type, message);
            }
        }
    });
}
