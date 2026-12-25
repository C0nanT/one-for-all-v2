import { Form, useForm } from '@inertiajs/react';
import { useState } from 'react';

import ActionsMenu from '@/shared/components/ActionsMenu';
import Button from '@/shared/components/Button';
import Dialog from '@/shared/components/Dialog';
import Field from '@/shared/components/Field';
import Icon from '@/shared/components/Icon';
import MoneyField from '@/modules/accounts-payable/MoneyField';
import { shortDate } from '@/modules/accounts-payable/date';
import { amountToDigits } from '@/modules/accounts-payable/money';
import { formatMoney } from '@/shared/lib/money';
import type { Note, UserOption } from '@/modules/accounts-payable/types';

interface AccountOption {
    id: number;
    name: string;
}

interface Props {
    notes: Note[];
    /** The accounts not deleted. */
    accounts: AccountOption[];
    users: UserOption[];
    /** Today in Brasília, `YYYY-MM-DD`. */
    today: string;
}

const DELETED_ACCOUNT = 'Deleted account';

/** The one-off expenses of the month on screen. They don't count towards the totals. */
export default function MonthNotes({ notes, accounts, users, today }: Props) {
    const [creating, setCreating] = useState(false);
    const [editing, setEditing] = useState<Note>();
    const { delete: destroy, processing: deleting } = useForm();

    const options = accounts.toSorted((a, b) => a.name.localeCompare(b.name, 'pt-BR'));

    return (
        <section aria-labelledby="notes-title" className="flex flex-col gap-3">
            <div className="flex flex-wrap items-center justify-between gap-3">
                <h2 id="notes-title" className="text-lg font-semibold tracking-tight">
                    Notes
                </h2>
                <Button variant="outline" onClick={() => setCreating(true)}>
                    <Icon name="plus" />
                    New note
                </Button>
            </div>

            {notes.length === 0 ? (
                <p className="rounded-xl border bg-card p-6 text-center text-sm text-muted-foreground">
                    No notes this month.
                </p>
            ) : (
                <ul className="divide-y rounded-xl border bg-card text-card-foreground">
                    {notes.map((note) => (
                        <li key={note.id} className="flex items-center gap-3 px-4 py-3 text-sm">
                            <div className="flex min-w-0 flex-1 flex-col gap-1">
                                <p className="font-medium break-words whitespace-pre-wrap">{note.text}</p>
                                <p className="text-muted-foreground">
                                    {shortDate(note.date)} · {note.account_name ?? DELETED_ACCOUNT} · {note.author.name}
                                </p>
                            </div>
                            <span className="font-medium whitespace-nowrap tabular-nums">
                                {formatMoney(note.amount)}
                            </span>
                            <ActionsMenu
                                label={`Actions for note ${note.text}`}
                                items={[
                                    { label: 'Edit note', onSelect: () => setEditing(note) },
                                    {
                                        label: 'Delete note',
                                        onSelect: () =>
                                            destroy(`/payable-account-notes/${note.id}`, { preserveScroll: true }),
                                        destructive: true,
                                        disabled: deleting,
                                    },
                                ]}
                            />
                        </li>
                    ))}
                </ul>
            )}

            <Dialog open={creating} title="New note" onClose={() => setCreating(false)}>
                <NoteForm accounts={options} users={users} today={today} onClose={() => setCreating(false)} />
            </Dialog>
            <Dialog open={editing !== undefined} title="Edit note" onClose={() => setEditing(undefined)}>
                {editing && (
                    <NoteForm
                        note={editing}
                        accounts={options}
                        users={users}
                        today={today}
                        onClose={() => setEditing(undefined)}
                    />
                )}
            </Dialog>
        </section>
    );
}

interface FormProps {
    /** The note being corrected. Without it the form starts blank. */
    note?: Note;
    accounts: AccountOption[];
    users: UserOption[];
    today: string;
    onClose: () => void;
}

function NoteForm({ note, accounts, users, today, onClose }: FormProps) {
    const [digits, setDigits] = useState(note ? amountToDigits(note.amount) : '');

    return (
        <Form
            action={note ? `/payable-account-notes/${note.id}` : '/payable-account-notes'}
            method={note ? 'put' : 'post'}
            options={{ preserveScroll: true }}
            onSuccess={onClose}
            className="flex flex-col gap-4"
        >
            {({ errors, processing }) => (
                <>
                    <Field label="Account" error={errors.payable_account_id}>
                        {(control) => (
                            <select
                                {...control}
                                name="payable_account_id"
                                defaultValue={note?.payable_account_id ?? ''}
                                required
                                autoFocus
                            >
                                <option value="" disabled>
                                    Choose an account
                                </option>
                                {note && note.account_name === null && (
                                    <option value={note.payable_account_id}>{DELETED_ACCOUNT}</option>
                                )}
                                {accounts.map((account) => (
                                    <option key={account.id} value={account.id}>
                                        {account.name}
                                    </option>
                                ))}
                            </select>
                        )}
                    </Field>
                    <Field label="Author" error={errors.user_id}>
                        {(control) => (
                            <select {...control} name="user_id" defaultValue={note?.author.id ?? ''} required>
                                <option value="" disabled>
                                    Choose an author
                                </option>
                                {users.map((user) => (
                                    <option key={user.id} value={user.id}>
                                        {user.name}
                                    </option>
                                ))}
                            </select>
                        )}
                    </Field>
                    <Field label="Text" error={errors.text}>
                        {(control) => (
                            <textarea
                                {...control}
                                name="text"
                                defaultValue={note?.text}
                                maxLength={1000}
                                rows={3}
                                required
                            />
                        )}
                    </Field>
                    <MoneyField
                        label="Amount"
                        name="amount"
                        digits={digits}
                        onChange={setDigits}
                        error={errors.amount}
                    />
                    <Field label="Date" error={errors.date}>
                        {(control) => (
                            <input {...control} type="date" name="date" defaultValue={note?.date ?? today} required />
                        )}
                    </Field>
                    <div className="flex justify-end gap-2">
                        <Button variant="outline" onClick={onClose}>
                            Cancel
                        </Button>
                        <Button type="submit" disabled={processing || digits === ''}>
                            {processing ? 'Saving…' : 'Save'}
                        </Button>
                    </div>
                </>
            )}
        </Form>
    );
}
