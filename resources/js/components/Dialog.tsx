import { type ReactNode, useEffect, useId, useRef } from 'react';

interface Props {
    open: boolean;
    title: string;
    onClose: () => void;
    children: ReactNode;
}

/** A modal dialog. Its content unmounts on close, so forms inside start clean the next time. */
export default function Dialog({ open, title, onClose, children }: Props) {
    const ref = useRef<HTMLDialogElement>(null);
    const titleId = useId();

    useEffect(() => {
        if (open) {
            ref.current?.showModal();
        } else {
            ref.current?.close();
        }
    }, [open]);

    return (
        <dialog
            ref={ref}
            aria-labelledby={titleId}
            onCancel={(event) => {
                event.preventDefault();
                onClose();
            }}
            onClose={() => open && onClose()}
            className="m-auto w-[calc(100%-2rem)] max-w-md rounded-xl border bg-card p-6 text-card-foreground shadow-lg backdrop:bg-black/50"
        >
            {open && (
                <div className="flex flex-col gap-4">
                    <h2 id={titleId} className="text-lg font-semibold">
                        {title}
                    </h2>
                    {children}
                </div>
            )}
        </dialog>
    );
}
