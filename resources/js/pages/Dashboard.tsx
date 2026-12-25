import { Form } from '@inertiajs/react';

export default function Dashboard() {
    return (
        <main className="flex min-h-svh flex-col gap-6 p-6">
            <header className="flex items-center justify-between gap-4">
                <h1 className="text-xl font-semibold">Dashboard</h1>
                <Form action="/logout" method="post">
                    {({ processing }) => (
                        <button
                            type="submit"
                            disabled={processing}
                            className="rounded-md border border-slate-300 px-3 py-2 text-sm font-medium hover:bg-slate-100 disabled:opacity-50"
                        >
                            Log out
                        </button>
                    )}
                </Form>
            </header>
        </main>
    );
}
