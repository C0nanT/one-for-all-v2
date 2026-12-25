import { Form, useForm } from '@inertiajs/react';
import { useState } from 'react';

import ActionsMenu from '@/shared/components/ActionsMenu';
import Button from '@/shared/components/Button';
import ConfirmDialog from '@/shared/components/ConfirmDialog';
import Dialog from '@/shared/components/Dialog';
import Field from '@/shared/components/Field';
import PaymentForm from '@/modules/accounts-payable/PaymentForm';
import type { Account, UserOption } from '@/modules/accounts-payable/types';

interface Props {
    account: Account;
    users: UserOption[];
    /** The month on screen, `YYYY-MM`. */
    period: string;
}

/** Correcting and deleting the account on a row, and its payment when there is one. */
export default function AccountActions({ account, users, period }: Props) {
    const [open, setOpen] = useState<'edit-payment' | 'delete-payment' | 'rename' | 'delete'>();
    const { delete: destroy, processing } = useForm();

    const { payment } = account;
    const accountUrl = `/accounts-payable/${account.id}`;
    const paymentUrl = `${accountUrl}/payments/${payment?.id}`;
    const close = () => setOpen(undefined);

    return (
        <>
            <ActionsMenu
                label={`Actions for ${account.name}`}
                items={[
                    ...(payment
                        ? [
                              { label: 'Edit payment', onSelect: () => setOpen('edit-payment') },
                              { label: 'Delete payment', onSelect: () => setOpen('delete-payment') },
                          ]
                        : []),
                    { label: 'Rename account', onSelect: () => setOpen('rename') },
                    { label: 'Delete account', onSelect: () => setOpen('delete'), destructive: true },
                ]}
            />

            {payment && (
                <>
                    <Dialog open={open === 'edit-payment'} title={`Edit payment of ${account.name}`} onClose={close}>
                        <PaymentForm
                            action={paymentUrl}
                            method="put"
                            payment={payment}
                            users={users}
                            period={period}
                            onClose={close}
                        />
                    </Dialog>
                    <ConfirmDialog
                        open={open === 'delete-payment'}
                        title="Delete payment"
                        description={`Delete the payment of "${account.name}"? This can't be undone.`}
                        confirmLabel="Delete"
                        processing={processing}
                        onConfirm={() => destroy(paymentUrl, { preserveScroll: true, onFinish: close })}
                        onClose={close}
                    />
                </>
            )}
            <Dialog open={open === 'rename'} title={`Rename ${account.name}`} onClose={close}>
                <Form
                    action={accountUrl}
                    method="put"
                    options={{ preserveScroll: true }}
                    onSuccess={close}
                    className="flex flex-col gap-4"
                >
                    {({ errors, processing }) => (
                        <>
                            <Field label="Name" error={errors.name}>
                                {(control) => (
                                    <input
                                        {...control}
                                        name="name"
                                        defaultValue={account.name}
                                        maxLength={80}
                                        required
                                        autoFocus
                                    />
                                )}
                            </Field>
                            <div className="flex justify-end gap-2">
                                <Button variant="outline" onClick={close}>
                                    Cancel
                                </Button>
                                <Button type="submit" disabled={processing}>
                                    Rename
                                </Button>
                            </div>
                        </>
                    )}
                </Form>
            </Dialog>
            <ConfirmDialog
                open={open === 'delete'}
                title="Delete account"
                description={`Delete "${account.name}"? It leaves every month, and what was already paid stays in the totals.`}
                confirmLabel="Delete"
                processing={processing}
                onConfirm={() => destroy(accountUrl, { preserveScroll: true, onFinish: close })}
                onClose={close}
            />
        </>
    );
}
