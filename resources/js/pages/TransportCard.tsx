import { Form, router } from '@inertiajs/react';
import { useEffect, useState } from 'react';

import Button from '@/components/Button';
import ConfirmDialog from '@/components/ConfirmDialog';
import Dialog from '@/components/Dialog';
import Field from '@/components/Field';
import { formatMoney } from '@/lib/money';

interface Card {
    id: number;
    name: string;
    description: string | null;
    username: string;
    card_number: string;
    cpf: string;
}

interface Balance {
    balance: string;
    fetched_at: string;
    cached: boolean;
    holder_name: string | null;
}

type BalanceState =
    | { status: 'loading' }
    | { status: 'loaded'; balance: Balance }
    | { status: 'failed'; message: string };

const UNAVAILABLE = 'Unable to fetch transport card balance. Please try again later.';
const SESSION_EXPIRED = 'Your session has expired. Reload the page to log in again.';

const dateTime = new Intl.DateTimeFormat('pt-BR', {
    dateStyle: 'short',
    timeStyle: 'medium',
    timeZone: 'America/Sao_Paulo',
});

/** The header Laravel checks on a `fetch` that changes something. */
function csrfHeader(): Record<string, string> {
    const token = /(?:^|; )XSRF-TOKEN=([^;]*)/.exec(document.cookie)?.[1];

    return token ? { 'X-XSRF-TOKEN': decodeURIComponent(token) } : {};
}

/** A `refresh` asks Tacom even when there is a balance from today. */
async function fetchBalance(cardId: number, refresh: boolean, signal: AbortSignal): Promise<BalanceState> {
    try {
        const response = await fetch(`/transport-card/${cardId}/balance`, {
            method: refresh ? 'PUT' : 'GET',
            headers: { Accept: 'application/json', ...(refresh && csrfHeader()) },
            signal,
        });

        if (response.ok) {
            return { status: 'loaded', balance: (await response.json()) as Balance };
        }

        if (response.status === 401 || response.status === 403) {
            return { status: 'failed', message: SESSION_EXPIRED };
        }

        if (response.status === 502 || response.status === 504) {
            const { message } = (await response.json()) as { message?: string };

            return { status: 'failed', message: message ?? UNAVAILABLE };
        }
    } catch {
        // No connection, or a proxy's answer that isn't JSON, reads the same to the operator.
    }

    return { status: 'failed', message: UNAVAILABLE };
}

/** Give it a `key` with the fields that identify the card at Tacom, so editing them fetches again. */
function CardBalance({ card }: { card: Card }) {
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
                        <span className="text-2xl font-semibold">{formatMoney(state.balance.balance)}</span>
                        {state.balance.cached && (
                            <span className="rounded-full border px-2 py-0.5 text-xs text-muted-foreground">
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

function CardForm({ card, onClose }: { card?: Card; onClose: () => void }) {
    return (
        <Form
            action={card ? `/transport-card/${card.id}` : '/transport-card'}
            method={card ? 'put' : 'post'}
            transform={({ password, ...data }) => (card && password === '' ? data : { ...data, password })}
            options={{ preserveScroll: true }}
            onSuccess={onClose}
            className="flex flex-col gap-4"
        >
            {({ errors, processing }) => (
                <>
                    <Field label="Name" error={errors.name}>
                        {(control) => (
                            <input {...control} name="name" defaultValue={card?.name} maxLength={80} required />
                        )}
                    </Field>
                    <Field label="Description (optional)" error={errors.description}>
                        {(control) => (
                            <textarea
                                {...control}
                                name="description"
                                defaultValue={card?.description ?? ''}
                                maxLength={500}
                                rows={2}
                            />
                        )}
                    </Field>
                    <Field label="Tacom username" error={errors.username}>
                        {(control) => (
                            <input
                                {...control}
                                name="username"
                                defaultValue={card?.username}
                                maxLength={255}
                                autoComplete="off"
                                required
                            />
                        )}
                    </Field>
                    <Field label="Tacom password" error={errors.password}>
                        {(control) => (
                            <input
                                {...control}
                                name="password"
                                type="password"
                                placeholder={card && 'Leave blank to keep the current password'}
                                maxLength={255}
                                autoComplete="new-password"
                                required={!card}
                            />
                        )}
                    </Field>
                    <Field label="Card number" error={errors.card_number}>
                        {(control) => (
                            <input
                                {...control}
                                name="card_number"
                                defaultValue={card?.card_number}
                                inputMode="numeric"
                                autoComplete="off"
                                required
                            />
                        )}
                    </Field>
                    <Field label="CPF" error={errors.cpf}>
                        {(control) => (
                            <input
                                {...control}
                                name="cpf"
                                defaultValue={card?.cpf}
                                placeholder="Digits only"
                                inputMode="numeric"
                                autoComplete="off"
                                required
                            />
                        )}
                    </Field>
                    <div className="flex justify-end gap-2">
                        <Button variant="outline" onClick={onClose}>
                            Cancel
                        </Button>
                        <Button type="submit" disabled={processing}>
                            {processing ? 'Saving…' : 'Save'}
                        </Button>
                    </div>
                </>
            )}
        </Form>
    );
}

function CardBlock({ card, onEdit, onDelete }: { card: Card; onEdit: () => void; onDelete: () => void }) {
    return (
        <li className="flex flex-col gap-4 rounded-xl border bg-card p-6 text-card-foreground shadow-sm">
            <header className="flex flex-col gap-1">
                <h2 className="font-semibold break-words">{card.name}</h2>
                {card.description && <p className="text-sm break-words text-muted-foreground">{card.description}</p>}
            </header>
            <dl className="grid grid-cols-[auto_1fr] gap-x-4 gap-y-1 text-sm">
                <dt className="text-muted-foreground">Card number</dt>
                <dd className="break-all">{card.card_number}</dd>
                <dt className="text-muted-foreground">Username</dt>
                <dd className="break-all">{card.username}</dd>
            </dl>
            <CardBalance key={[card.card_number, card.cpf, card.username].join('|')} card={card} />
            <div className="mt-auto flex justify-end gap-2">
                <Button variant="outline" aria-label={`Edit ${card.name}`} onClick={onEdit}>
                    Edit
                </Button>
                <Button variant="destructive" aria-label={`Delete ${card.name}`} onClick={onDelete}>
                    Delete
                </Button>
            </div>
        </li>
    );
}

export default function TransportCard({ cards }: { cards: Card[] }) {
    const [adding, setAdding] = useState(false);
    const [editing, setEditing] = useState<Card>();
    const [deleting, setDeleting] = useState<Card>();
    const [processing, setProcessing] = useState(false);

    function destroy(card: Card) {
        router.delete(`/transport-card/${card.id}`, {
            preserveScroll: true,
            onStart: () => setProcessing(true),
            onFinish: () => {
                setProcessing(false);
                setDeleting(undefined);
            },
        });
    }

    return (
        <>
            <header className="flex flex-wrap items-center justify-between gap-4">
                <h1 className="text-xl font-semibold">Transport card</h1>
                {cards.length > 0 && <Button onClick={() => setAdding(true)}>Add card</Button>}
            </header>

            {cards.length > 0 ? (
                <ul className="grid gap-4 md:grid-cols-2 xl:grid-cols-3">
                    {cards.map((card) => (
                        <CardBlock
                            key={card.id}
                            card={card}
                            onEdit={() => setEditing(card)}
                            onDelete={() => setDeleting(card)}
                        />
                    ))}
                </ul>
            ) : (
                <div className="flex flex-col items-center gap-4 rounded-xl border border-dashed p-10 text-center">
                    <p className="text-sm text-muted-foreground">
                        No transport cards yet. Add your first card to follow its balance.
                    </p>
                    <Button onClick={() => setAdding(true)}>Add card</Button>
                </div>
            )}

            <Dialog open={adding} title="Add card" onClose={() => setAdding(false)}>
                <CardForm onClose={() => setAdding(false)} />
            </Dialog>
            <Dialog open={editing !== undefined} title="Edit card" onClose={() => setEditing(undefined)}>
                <CardForm card={editing} onClose={() => setEditing(undefined)} />
            </Dialog>
            <ConfirmDialog
                open={deleting !== undefined}
                title="Delete card"
                description={`Delete "${deleting?.name}"? This can't be undone.`}
                confirmLabel="Delete"
                processing={processing}
                onConfirm={() => deleting && destroy(deleting)}
                onClose={() => setDeleting(undefined)}
            />
        </>
    );
}
