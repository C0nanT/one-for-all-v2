import { formatMoney } from '@/shared/lib/money';
import { payerColor } from '@/modules/accounts-payable/payers';
import type { Summary, UserOption } from '@/modules/accounts-payable/types';

interface Props {
    summary: Summary;
    users: UserOption[];
    accountCount: number;
    settledCount: number;
}

export default function MonthSummary({ summary, users, accountCount, settledCount }: Props) {
    return (
        <section
            aria-label="Month summary"
            className="grid gap-6 rounded-xl border bg-card p-6 text-card-foreground lg:grid-cols-[auto_1fr] lg:gap-12"
        >
            <div>
                <p className="text-sm text-muted-foreground">Total paid</p>
                <p className="mt-1 text-4xl font-semibold tracking-tight tabular-nums">{formatMoney(summary.total)}</p>
                <p className="mt-2 text-sm text-muted-foreground">
                    {settledCount} of {accountCount} accounts settled
                </p>
            </div>
            {summary.payers.length === 0 ? (
                <p className="self-center text-sm text-muted-foreground">Nothing paid by anyone this month.</p>
            ) : (
                <ul className="flex min-w-0 flex-wrap gap-1 self-center">
                    {summary.payers.map((payer) => (
                        // Never narrower than its text, so a small share stays readable.
                        <li
                            key={payer.id}
                            className="flex min-w-max basis-0 flex-col gap-1.5"
                            style={{ flexGrow: payer.percentage }}
                        >
                            <p className="max-w-40 truncate text-sm text-muted-foreground">{payer.name}</p>
                            <p
                                className={`flex h-9 items-center justify-between gap-2 rounded-md px-2 text-xs tabular-nums sm:px-3 sm:text-sm ${payerColor(users, payer.id).soft}`}
                            >
                                <span className="font-medium">{formatMoney(payer.amount)}</span>
                                <span>{payer.percentage.replace('.', ',')}%</span>
                            </p>
                        </li>
                    ))}
                </ul>
            )}
        </section>
    );
}
