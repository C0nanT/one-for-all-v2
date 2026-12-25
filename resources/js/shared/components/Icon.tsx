const paths = {
    home: 'M3 11l9-7 9 7v9a1 1 0 0 1-1 1h-5v-6H9v6H4a1 1 0 0 1-1-1z',
    bill: 'M6 3h12v18l-3-2-3 2-3-2-3 2zM9 8h6M9 12h6',
    card: 'M3 6h18v12H3zM3 10h18M7 15h3',
    menu: 'M4 7h16M4 12h16M4 17h16',
    left: 'M15 6l-6 6 6 6',
    right: 'M9 6l6 6-6 6',
    plus: 'M12 5v14M5 12h14',
    dots: 'M5 12h.01M12 12h.01M19 12h.01',
    theme: 'M12 3a9 9 0 1 0 0 18zM12 3a9 9 0 0 1 0 18',
    exit: 'M14 4h5v16h-5M4 12h11M11 8l4 4-4 4',
};

export type IconName = keyof typeof paths;

/** Decorative: the control around it needs its own text or `aria-label`. */
export default function Icon({ name, className = 'size-4' }: { name: IconName; className?: string }) {
    return (
        <svg
            viewBox="0 0 24 24"
            fill="none"
            stroke="currentColor"
            strokeWidth={name === 'dots' ? 3 : 1.8}
            strokeLinecap="round"
            strokeLinejoin="round"
            aria-hidden="true"
            className={`shrink-0 ${className}`}
        >
            <path d={paths[name]} />
        </svg>
    );
}
