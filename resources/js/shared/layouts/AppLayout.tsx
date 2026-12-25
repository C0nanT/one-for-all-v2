import { Form, Link, usePage } from '@inertiajs/react';
import { type ReactNode, useEffect, useRef, useState } from 'react';

import Button from '@/shared/components/Button';
import Icon, { type IconName } from '@/shared/components/Icon';
import { useTheme } from '@/shared/lib/theme';

const pages: { href: string; label: string; icon: IconName }[] = [
    { href: '/', label: 'Dashboard', icon: 'home' },
    { href: '/accounts-payable', label: 'Accounts payable', icon: 'bill' },
    { href: '/transport-card', label: 'Transport card', icon: 'card' },
];

const menuItem =
    'flex w-full items-center gap-3 rounded-md px-3 py-2 text-sm font-medium text-muted-foreground hover:bg-sidebar-accent hover:text-sidebar-accent-foreground disabled:opacity-50 aria-[current=page]:bg-sidebar-primary/10 aria-[current=page]:text-sidebar-primary';

function Menu({ onNavigate }: { onNavigate?: () => void }) {
    const path = usePage().url.split('?')[0];
    const { dark, toggle } = useTheme();

    return (
        <div className="flex h-full flex-col gap-5 p-3">
            <p className="px-3 pt-3 text-lg font-semibold tracking-tight">One-for-All</p>
            <nav aria-label="Main" className="flex flex-col gap-1">
                {pages.map((page) => {
                    const current = page.href === '/' ? path === '/' : path.startsWith(page.href);

                    return (
                        <Link
                            key={page.href}
                            href={page.href}
                            onClick={onNavigate}
                            aria-current={current ? 'page' : undefined}
                            className={menuItem}
                        >
                            <Icon name={page.icon} className="size-5" />
                            {page.label}
                        </Link>
                    );
                })}
            </nav>
            <div className="mt-auto flex flex-col gap-1">
                <button type="button" className={menuItem} onClick={toggle}>
                    <Icon name="theme" className="size-5" />
                    {dark ? 'Light theme' : 'Dark theme'}
                </button>
                <Form action="/logout" method="post">
                    {({ processing }) => (
                        <button type="submit" className={menuItem} disabled={processing}>
                            <Icon name="exit" className="size-5" />
                            Log out
                        </button>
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
                    <Icon name="menu" />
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
            <main className="min-w-0 flex-1 p-4 md:p-6">
                <div className="mx-auto flex max-w-5xl flex-col gap-6">{children}</div>
            </main>
        </div>
    );
}
