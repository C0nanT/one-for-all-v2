import { useEffect, useState } from 'react';

import Button from '@/shared/components/Button';
import { formatMoney } from '@/shared/lib/money';
import { fetchBalance } from '@/modules/transport-card/balance';
import type { BalanceState, Card } from '@/modules/transport-card/types';

const dateTime = new Intl.DateTimeFormat('pt-BR', {
    dateStyle: 'short',
    timeStyle: 'medium',
    timeZone: 'America/Sao_Paulo',
});

/** Give it a `key` with the fields that identify the card at Tacom, so editing them fetches again. */
export default function CardBalance({ card }: { card: Card }) {
    const [state, setState] = useState<BalanceState>({ status: 'loading' });
    const [refreshes, setRefreshes] = useState(0);

    useEffect(() => {
        const controller = new AbortController();

        void fetchBalance(card.id, refreshes > 0, controller.signal).then((next) => {
            if (!controller.signal.aborted) {
                setState(next);
            }
        });

        return () => controller.abort();
    }, [card.id, refreshes]);

    function refresh() {
        setState({ status: 'loading' });
        setRefreshes(refreshes + 1);
    }

    return (
        <div aria-live="polite" aria-busy={state.status === 'loading'} className="flex flex-col gap-2 text-sm">
            {state.status === 'loading' && <p className="text-muted-foreground">Fetching balance…</p>}
            {state.status === 'failed' && <p className="text-destructive">{state.message}</p>}
            {state.status === 'loaded' && (
                <>
                    <p className="flex flex-wrap items-center gap-2">
                        <span className="text-4xl font-semibold tracking-tight tabular-nums">
                            {formatMoney(state.balance.balance)}
                        </span>
                        {state.balance.cached && (
                            <span className="rounded-full bg-muted px-2.5 py-0.5 text-xs font-medium text-muted-foreground">
                                Cached
                            </span>
                        )}
                    </p>
                    <dl className="grid grid-cols-[auto_1fr] gap-x-4 gap-y-1">
                        <dt className="text-muted-foreground">Holder</dt>
                        <dd className="break-words">{state.balance.holder_name ?? '—'}</dd>
                        <dt className="text-muted-foreground">Last update</dt>
                        <dd>
                            <time dateTime={state.balance.fetched_at}>
                                {dateTime.format(new Date(state.balance.fetched_at))}
                            </time>
                        </dd>
                    </dl>
                </>
            )}
            <Button
                variant="outline"
                className="self-start"
                aria-label={`${state.status === 'failed' ? 'Try again for' : 'Refresh'} ${card.name}`}
                disabled={state.status === 'loading'}
                onClick={refresh}
            >
                {state.status === 'failed' ? 'Try again' : 'Refresh'}
            </Button>
        </div>
    );
}
