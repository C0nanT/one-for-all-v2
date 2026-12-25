import { Link } from '@inertiajs/react';

import Icon from '@/shared/components/Icon';
import PageHeader from '@/shared/components/PageHeader';
import StatusDonut from '@/modules/home/StatusDonut';
import { formatMonth } from '@/shared/lib/date';
import type { Counts } from '@/modules/home/types';

interface Props {
    /** `YYYY-MM` */
    period: string;
    counts: Counts;
}

export default function Dashboard({ period, counts }: Props) {
    const total = counts.paid + counts.unpaid + counts.paid_zero;

    return (
        <>
            <PageHeader title="Dashboard" />

            <Link
                href={`/accounts-payable?period=${period}`}
                className="group block max-w-lg rounded-xl border bg-card p-6 text-card-foreground hover:border-primary/50"
            >
                <div className="flex items-start justify-between gap-3">
                    <div>
                        <h2 className="text-lg font-semibold tracking-tight">Accounts payable</h2>
                        <p className="text-sm text-muted-foreground first-letter:uppercase">{formatMonth(period)}</p>
                    </div>
                    <Icon name="right" className="mt-1 size-5 text-muted-foreground group-hover:text-primary" />
                </div>

                {total === 0 ? (
                    <p className="mt-4 text-sm text-muted-foreground">No accounts in this month.</p>
                ) : (
                    <StatusDonut counts={counts} />
                )}
            </Link>
        </>
    );
}
