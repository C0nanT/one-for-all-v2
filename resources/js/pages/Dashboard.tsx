import { Link } from '@inertiajs/react';

import StatusDonut from '@/components/StatusDonut';
import { formatMonth } from '@/lib/date';
import type { Counts } from '@/types/payable-accounts';

interface Props {
    /** `YYYY-MM` */
    period: string;
    counts: Counts;
}

export default function Dashboard({ period, counts }: Props) {
    const total = counts.paid + counts.unpaid + counts.paid_zero;

    return (
        <>
            <h1 className="text-xl font-semibold">Dashboard</h1>

            <Link
                href={`/accounts-payable?period=${period}`}
                className="mt-4 block max-w-md rounded-lg border bg-card p-4 text-card-foreground hover:bg-accent"
            >
                <h2 className="font-medium">Accounts payable</h2>
                <p className="text-sm text-muted-foreground">{formatMonth(period)}</p>

                {total === 0 ? (
                    <p className="mt-4 text-sm text-muted-foreground">No accounts in this month.</p>
                ) : (
                    <StatusDonut counts={counts} />
                )}
            </Link>
        </>
    );
}
