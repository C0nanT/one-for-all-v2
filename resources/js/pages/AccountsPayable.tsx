import { Form, Link, router, usePage } from '@inertiajs/react';
import { useEffect, useState } from 'react';

import Button from '@/components/Button';
import Dialog from '@/components/Dialog';
import Field from '@/components/Field';

interface Account {
    id: number;
    name: string;
    status: 'unpaid';
}

interface Props {
    /** `YYYY-MM` */
    period: string;
    min_period: string;
    accounts: Account[];
}

const statusLabels = { unpaid: 'Unpaid' };

const monthName = new Intl.DateTimeFormat('pt-BR', { month: 'long', year: 'numeric', timeZone: 'UTC' });

const monthLink =
    'rounded-md border border-input bg-background px-3 py-2 text-sm font-medium hover:bg-accent hover:text-accent-foreground';

const hrefFor = (period: string) => `/accounts-payable?period=${period}`;

function shift(period: string, months: number) {
    const [year, month] = period.split('-').map(Number);

    return new Date(Date.UTC(year, month - 1 + months)).toISOString().slice(0, 7);
}

export default function AccountsPayable({ period, min_period, accounts }: Props) {
    const [creating, setCreating] = useState(false);
    const { url } = usePage();

    // The address names the month even when the page was opened without one, so a reload keeps it.
    useEffect(() => {
        if (url !== hrefFor(period)) {
            router.replace({ url: hrefFor(period), preserveState: true, preserveScroll: true, preserveFlash: true });
        }
    }, [url, period]);

    return (
        <>
            <div className="flex flex-wrap items-center justify-between gap-3">
                <h1 className="text-xl font-semibold">Accounts payable</h1>
                <Button onClick={() => setCreating(true)}>New account</Button>
            </div>

            <nav aria-label="Month" className="flex items-center justify-between gap-3 sm:justify-start">
                {period > min_period ? (
                    <Link href={hrefFor(shift(period, -1))} className={monthLink}>
                        Previous
                    </Link>
                ) : (
                    <Button variant="outline" disabled>
                        Previous
                    </Button>
                )}
                <p className="min-w-44 text-center font-medium first-letter:uppercase" aria-live="polite">
                    {monthName.format(new Date(`${period}-01T00:00:00Z`))}
                </p>
                <Link href={hrefFor(shift(period, 1))} className={monthLink}>
                    Next
                </Link>
            </nav>

            {accounts.length === 0 ? (
                <p className="text-sm text-muted-foreground">No accounts yet.</p>
            ) : (
                <div className="overflow-x-auto rounded-lg border bg-card text-card-foreground">
                    <table className="w-full text-left text-sm">
                        <thead className="text-muted-foreground">
                            <tr>
                                <th className="p-3 font-medium">Account</th>
                                <th className="p-3 font-medium">Status</th>
                            </tr>
                        </thead>
                        <tbody>
                            {accounts.map((account) => (
                                <tr key={account.id} className="border-t">
                                    <td className="p-3 break-words">{account.name}</td>
                                    <td className="p-3">{statusLabels[account.status]}</td>
                                </tr>
                            ))}
                        </tbody>
                    </table>
                </div>
            )}

            <Dialog open={creating} title="New account" onClose={() => setCreating(false)}>
                <Form
                    action="/accounts-payable"
                    method="post"
                    options={{ preserveScroll: true }}
                    onSuccess={() => setCreating(false)}
                    className="flex flex-col gap-4"
                >
                    {({ errors, processing }) => (
                        <>
                            <Field label="Name" error={errors.name}>
                                {(control) => <input {...control} name="name" maxLength={80} required autoFocus />}
                            </Field>
                            <div className="flex justify-end gap-2">
                                <Button variant="outline" onClick={() => setCreating(false)}>
                                    Cancel
                                </Button>
                                <Button type="submit" disabled={processing}>
                                    Create
                                </Button>
                            </div>
                        </>
                    )}
                </Form>
            </Dialog>
        </>
    );
}
