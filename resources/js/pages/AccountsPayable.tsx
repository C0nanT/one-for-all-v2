import { Form, Link, router, usePage } from '@inertiajs/react';
import { useEffect, useState } from 'react';

import AccountActions from '@/modules/accounts-payable/AccountActions';
import Button from '@/shared/components/Button';
import Dialog from '@/shared/components/Dialog';
import Field from '@/shared/components/Field';
import Icon from '@/shared/components/Icon';
import MonthNotes from '@/modules/accounts-payable/MonthNotes';
import MonthSummary from '@/modules/accounts-payable/MonthSummary';
import PageHeader from '@/shared/components/PageHeader';
import PaymentForm from '@/modules/accounts-payable/PaymentForm';
import { formatMonth } from '@/shared/lib/date';
import { formatMoney } from '@/shared/lib/money';
import { payerColor } from '@/modules/accounts-payable/payers';
import type { Account, Note, Summary, UserOption } from '@/modules/accounts-payable/types';

interface Props {
    /** `YYYY-MM` */
    period: string;
    min_period: string;
    accounts: Account[];
    summary: Summary;
    users: UserOption[];
    notes: Note[];
    /** Today in Brasília, `YYYY-MM-DD`. */
    today: string;
}

type Filter = 'all' | 'unpaid' | 'settled';

const filters: { key: Filter; label: string }[] = [
    { key: 'all', label: 'All' },
    { key: 'unpaid', label: 'Unpaid' },
    { key: 'settled', label: 'Settled' },
];

const statuses = {
    unpaid: { label: 'Unpaid', className: 'bg-warning-soft text-warning' },
    paid: { label: 'Paid', className: 'bg-success-soft text-success' },
    paid_zero: { label: 'No charge', className: 'bg-muted text-muted-foreground' },
};

const monthLink = 'flex h-full w-9 items-center justify-center rounded-md hover:bg-accent';

const hrefFor = (period: string) => `/accounts-payable?period=${period}`;

function shift(period: string, months: number) {
    const [year, month] = period.split('-').map(Number);

    return new Date(Date.UTC(year, month - 1 + months)).toISOString().slice(0, 7);
}

export default function AccountsPayable({ period, min_period, accounts, summary, users, notes, today }: Props) {
    const [creating, setCreating] = useState(false);
    const [paying, setPaying] = useState<Account>();
    const [filter, setFilter] = useState<Filter>('all');
    const { url } = usePage();

    const settled = accounts.filter((account) => account.payment);
    const unpaid = accounts.filter((account) => !account.payment);
    const visible = { all: accounts, unpaid, settled }[filter];
    const counts = { all: accounts.length, unpaid: unpaid.length, settled: settled.length };

    // The address names the month even when the page was opened without one, so a reload keeps it.
    useEffect(() => {
        if (url !== hrefFor(period)) {
            router.replace({ url: hrefFor(period), preserveState: true, preserveScroll: true, preserveFlash: true });
        }
    }, [url, period]);

    return (
        <>
            <PageHeader title="Accounts payable">
                <nav
                    aria-label="Month"
                    className="order-last flex h-9 w-full items-center justify-between rounded-md border bg-card lg:order-none lg:w-auto"
                >
                    {period > min_period ? (
                        <Link href={hrefFor(shift(period, -1))} aria-label="Previous month" className={monthLink}>
                            <Icon name="left" />
                        </Link>
                    ) : (
                        <span aria-hidden="true" className={`${monthLink} pointer-events-none opacity-30`}>
                            <Icon name="left" />
                        </span>
                    )}
                    <p className="min-w-40 text-center text-sm font-medium first-letter:uppercase" aria-live="polite">
                        {formatMonth(period)}
                    </p>
                    <Link href={hrefFor(shift(period, 1))} aria-label="Next month" className={monthLink}>
                        <Icon name="right" />
                    </Link>
                </nav>
                <Button onClick={() => setCreating(true)}>
                    <Icon name="plus" />
                    New account
                </Button>
            </PageHeader>

            <MonthSummary
                summary={summary}
                users={users}
                accountCount={accounts.length}
                settledCount={counts.settled}
            />

            <section aria-label="Accounts" className="@container rounded-xl border bg-card text-card-foreground">
                <div className="flex gap-1 border-b p-2">
                    {filters.map(({ key, label }) => (
                        <button
                            key={key}
                            type="button"
                            aria-pressed={filter === key}
                            onClick={() => setFilter(key)}
                            className="rounded-md px-3 py-1.5 text-sm font-medium text-muted-foreground hover:text-foreground aria-pressed:bg-muted aria-pressed:text-foreground"
                        >
                            {label} <span className="font-normal tabular-nums">{counts[key]}</span>
                        </button>
                    ))}
                </div>
                {visible.length === 0 ? (
                    <p className="p-6 text-center text-sm text-muted-foreground">
                        {accounts.length === 0 ? 'No accounts yet.' : `No ${filter} accounts this month.`}
                    </p>
                ) : (
                    <ul className="divide-y">
                        {visible.map((account) => (
                            <AccountRow
                                key={account.id}
                                account={account}
                                users={users}
                                period={period}
                                onPay={() => setPaying(account)}
                            />
                        ))}
                    </ul>
                )}
            </section>

            <MonthNotes notes={notes} accounts={accounts} users={users} today={today} />

            <Dialog open={paying !== undefined} title={`Pay ${paying?.name}`} onClose={() => setPaying(undefined)}>
                {paying && (
                    <PaymentForm
                        action={`/accounts-payable/${paying.id}/payments`}
                        method="post"
                        users={users}
                        period={period}
                        onClose={() => setPaying(undefined)}
                    />
                )}
            </Dialog>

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

interface RowProps {
    account: Account;
    users: UserOption[];
    period: string;
    onPay: () => void;
}

/** In a narrow list, who paid and how much go to a second line. */
function AccountRow({ account, users, period, onPay }: RowProps) {
    const { payment } = account;
    const status = statuses[account.status];

    return (
        <li className="grid grid-cols-[minmax(0,1fr)_auto_auto] items-center gap-x-4 px-4 py-2.5 text-sm hover:bg-accent/50 @2xl:grid-cols-[minmax(0,1fr)_6rem_9rem_8rem_6.5rem]">
            <p className="font-medium break-words">{account.name}</p>
            <p
                className={`justify-self-start rounded-full px-2.5 py-0.5 text-xs font-medium whitespace-nowrap ${status.className}`}
            >
                {status.label}
            </p>
            <div className="col-span-full row-start-2 flex min-w-0 items-center gap-2 text-muted-foreground empty:hidden @2xl:contents">
                {payment && (
                    <>
                        <p className="flex min-w-0 items-center gap-2 @2xl:col-start-3">
                            {payment.payer && (
                                <>
                                    <span
                                        aria-hidden="true"
                                        className={`size-2.5 shrink-0 rounded-full ${payerColor(users, payment.payer.id).solid}`}
                                    />
                                    <span className="truncate">{payment.payer.name}</span>
                                </>
                            )}
                        </p>
                        <p className="font-medium whitespace-nowrap text-foreground tabular-nums @2xl:col-start-4 @2xl:text-right">
                            {formatMoney(payment.amount)}
                        </p>
                    </>
                )}
            </div>
            <div className="col-start-3 row-start-1 flex items-center justify-end gap-1 @2xl:col-start-5">
                {!payment && (
                    <Button variant="soft" aria-label={`Pay ${account.name}`} onClick={onPay}>
                        Pay
                    </Button>
                )}
                <AccountActions account={account} users={users} period={period} />
            </div>
        </li>
    );
}
