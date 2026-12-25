import { Link } from '@inertiajs/react';

import StatusDonut, { type Counts } from '@/components/StatusDonut';

interface Props {
    /** `YYYY-MM` */
    period: string;
    counts: Counts;
}

const monthName = new Intl.DateTimeFormat('pt-BR', { month: 'long', year: 'numeric', timeZone: 'UTC' });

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
                <p className="text-sm text-muted-foreground">{monthName.format(new Date(`${period}-01`))}</p>

                {total === 0 ? (
                    <p className="mt-4 text-sm text-muted-foreground">No accounts in this month.</p>
                ) : (
                    <StatusDonut counts={counts} />
                )}
            </Link>
        </>
    );
}
