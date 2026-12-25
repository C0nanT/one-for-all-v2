import { useEffect, useRef, useSyncExternalStore } from 'react';

import { currentToasts, dismissToast, subscribeToToasts, type Toast } from '@/shared/lib/toast';

const noToasts: Toast[] = [];

export default function Toaster() {
    const toasts = useSyncExternalStore(subscribeToToasts, currentToasts, () => noToasts);
    const ref = useRef<HTMLDivElement>(null);

    // Showing it again puts it above any dialog opened since, which `z-index` can't do.
    useEffect(() => {
        ref.current?.hidePopover();

        if (toasts.length > 0) {
            ref.current?.showPopover();
        }
    }, [toasts]);

    return (
        <div
            ref={ref}
            popover="manual"
            aria-live="polite"
            className="pointer-events-none fixed inset-x-4 top-auto bottom-4 flex w-auto flex-col items-end gap-2 overflow-visible bg-transparent"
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
