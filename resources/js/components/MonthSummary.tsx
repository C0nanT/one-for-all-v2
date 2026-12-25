import { formatMoney } from '@/lib/money';

export interface Summary {
    total: string;
    payers: {
        id: number;
        name: string;
        amount: string;
        /** `0.0` to `100.0` */
        percentage: string;
    }[];
}

export default function MonthSummary({ summary }: { summary: Summary }) {
    return (
        <section aria-label="Month summary" className="rounded-lg border bg-card p-4 text-card-foreground">
            <p className="text-sm text-muted-foreground">Total</p>
            <p className="text-2xl font-semibold">{formatMoney(summary.total)}</p>

            {summary.payers.length > 0 && (
                <ul className="mt-4 flex flex-col gap-3 text-sm">
                    {summary.payers.map((payer) => (
                        <li key={payer.id} className="flex flex-col gap-1">
                            <div className="flex flex-wrap justify-between gap-x-3">
                                <span className="font-medium break-all">{payer.name}</span>
                                <span>
                                    {formatMoney(payer.amount)}{' '}
                                    <span className="text-muted-foreground">
                                        ({payer.percentage.replace('.', ',')}%)
                                    </span>
                                </span>
                            </div>
                            <div aria-hidden="true" className="h-2 overflow-hidden rounded-full bg-muted">
                                <div
                                    className="h-full rounded-full bg-primary"
                                    style={{ width: `${payer.percentage}%` }}
                                />
                            </div>
                        </li>
                    ))}
                </ul>
            )}
        </section>
    );
}
