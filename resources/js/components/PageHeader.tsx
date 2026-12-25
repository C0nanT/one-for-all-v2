import type { ReactNode } from 'react';

export default function PageHeader({ title, children }: { title: string; children?: ReactNode }) {
    return (
        <header className="flex min-h-9 flex-wrap items-center gap-3">
            <h1 className="mr-auto text-2xl font-semibold tracking-tight">{title}</h1>
            {children}
        </header>
    );
}
