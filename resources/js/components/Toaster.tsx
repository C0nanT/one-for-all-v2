import { useSyncExternalStore } from 'react';

import { currentToasts, dismissToast, subscribeToToasts, type Toast } from '@/lib/toast';

const noToasts: Toast[] = [];

export default function Toaster() {
    const toasts = useSyncExternalStore(subscribeToToasts, currentToasts, () => noToasts);

    return (
        <div
            aria-live="polite"
            className="pointer-events-none fixed inset-x-4 bottom-4 z-50 flex flex-col items-end gap-2"
        >
            {toasts.map((toast) => (
                <div
                    key={toast.id}
                    role={toast.type === 'error' ? 'alert' : 'status'}
                    className={`pointer-events-auto flex w-full max-w-sm items-start gap-3 rounded-lg border bg-popover p-4 text-sm text-popover-foreground shadow-lg ${
                        toast.type === 'error' ? 'border-destructive' : 'border-success'
                    }`}
                >
                    <p className={`flex-1 ${toast.type === 'error' ? 'text-destructive' : 'text-success'}`}>
                        {toast.message}
                    </p>
                    <button type="button" aria-label="Dismiss" onClick={() => dismissToast(toast.id)}>
                        ×
                    </button>
                </div>
            ))}
        </div>
    );
}
