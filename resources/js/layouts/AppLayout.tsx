import { Form, Link, usePage } from '@inertiajs/react';
import { type ReactNode, useEffect, useRef, useState } from 'react';

import Button from '@/components/Button';
import { useTheme } from '@/lib/theme';

const pages = [
    { href: '/', label: 'Dashboard' },
    { href: '/accounts-payable', label: 'Accounts payable' },
    { href: '/transport-card', label: 'Transport card' },
];

function Menu({ onNavigate }: { onNavigate?: () => void }) {
    const path = usePage().url.split('?')[0];
    const { dark, toggle } = useTheme();

    return (
        <div className="flex h-full flex-col gap-6 p-4">
            <p className="px-3 text-lg font-semibold">One-for-All</p>
            <nav aria-label="Main" className="flex flex-col gap-1">
                {pages.map((page) => {
                    const current = page.href === '/' ? path === '/' : path.startsWith(page.href);

                    return (
                        <Link
                            key={page.href}
                            href={page.href}
                            onClick={onNavigate}
                            aria-current={current ? 'page' : undefined}
                            className="rounded-md px-3 py-2 text-sm font-medium hover:bg-sidebar-accent aria-[current=page]:bg-sidebar-primary aria-[current=page]:text-sidebar-primary-foreground"
                        >
                            {page.label}
                        </Link>
                    );
                })}
            </nav>
            <div className="mt-auto flex flex-col gap-2">
                <Button variant="ghost" className="justify-start" onClick={toggle}>
                    {dark ? 'Light theme' : 'Dark theme'}
                </Button>
                <Form action="/logout" method="post">
                    {({ processing }) => (
                        <Button type="submit" variant="ghost" className="w-full justify-start" disabled={processing}>
                            Log out
                        </Button>
                    )}
                </Form>
            </div>
        </div>
    );
}

export default function AppLayout({ children }: { children: ReactNode }) {
    const [open, setOpen] = useState(false);
    const drawer = useRef<HTMLDialogElement>(null);

    useEffect(() => {
        if (open) {
            drawer.current?.showModal();
        } else {
            drawer.current?.close();
        }
    }, [open]);

    return (
        <div className="min-h-svh md:flex">
            <aside className="sticky top-0 hidden h-svh w-60 shrink-0 border-r border-sidebar-border bg-sidebar text-sidebar-foreground md:block">
                <Menu />
            </aside>
            <header className="flex items-center gap-3 border-b border-sidebar-border bg-sidebar p-3 text-sidebar-foreground md:hidden">
                <Button variant="outline" aria-expanded={open} onClick={() => setOpen(true)}>
                    Menu
                </Button>
                <span className="font-semibold">One-for-All</span>
            </header>
            <dialog
                ref={drawer}
                aria-label="Menu"
                onClose={() => setOpen(false)}
                onClick={(event) => event.target === event.currentTarget && setOpen(false)}
                className="m-0 h-dvh max-h-none w-64 max-w-[80%] border-r border-sidebar-border bg-sidebar text-sidebar-foreground backdrop:bg-black/50"
            >
                {open && <Menu onNavigate={() => setOpen(false)} />}
            </dialog>
            <main className="flex min-w-0 flex-1 flex-col gap-6 p-4 md:p-6">{children}</main>
        </div>
    );
}
