import { type ReactNode, useId } from 'react';

const controlClasses =
    'w-full rounded-md border border-input bg-background px-3 py-2 text-sm disabled:opacity-50 aria-invalid:border-destructive';

export interface FieldControl {
    id: string;
    className: string;
    'aria-invalid': boolean;
    'aria-describedby': string | undefined;
}

interface Props {
    label: string;
    error?: string;
    /** Renders the `input`, `select` or `textarea`, which spreads the given attributes. */
    children: (control: FieldControl) => ReactNode;
}

export default function Field({ label, error, children }: Props) {
    const id = useId();
    const errorId = `${id}-error`;

    return (
        <div className="flex flex-col gap-2">
            <label htmlFor={id} className="text-sm font-medium">
                {label}
            </label>
            {children({
                id,
                className: controlClasses,
                'aria-invalid': Boolean(error),
                'aria-describedby': error ? errorId : undefined,
            })}
            {error && (
                <p id={errorId} role="alert" className="text-sm text-destructive">
                    {error}
                </p>
            )}
        </div>
    );
}
