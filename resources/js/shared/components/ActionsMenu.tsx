import { useId } from 'react';

import Icon from '@/shared/components/Icon';

interface Props {
    label: string;
    items: { label: string; onSelect: () => void; destructive?: boolean; disabled?: boolean }[];
}

/** The less used actions of a row, behind a "⋯" button. */
export default function ActionsMenu({ label, items }: Props) {
    const id = useId();

    return (
        <>
            <button
                type="button"
                popoverTarget={id}
                aria-label={label}
                className="inline-flex size-9 shrink-0 items-center justify-center rounded-md text-muted-foreground hover:bg-accent hover:text-foreground"
            >
                <Icon name="dots" />
            </button>
            {/* The popover is anchored to the button that opens it. */}
            <div
                id={id}
                popover="auto"
                className="inset-auto mx-0 my-1 min-w-44 rounded-lg border bg-popover p-1 text-sm text-popover-foreground shadow-lg [position-area:bottom_span-left] [position-try-fallbacks:flip-block]"
            >
                {items.map((item) => (
                    <button
                        key={item.label}
                        type="button"
                        popoverTarget={id}
                        popoverTargetAction="hide"
                        disabled={item.disabled}
                        onClick={item.onSelect}
                        className={`block w-full rounded-md px-3 py-2 text-left hover:bg-accent disabled:pointer-events-none disabled:opacity-50 ${item.destructive ? 'text-destructive' : ''}`}
                    >
                        {item.label}
                    </button>
                ))}
            </div>
        </>
    );
}
