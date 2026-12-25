import { router } from '@inertiajs/react';
import { useState } from 'react';

import Button from '@/components/Button';
import ConfirmDialog from '@/components/ConfirmDialog';
import Dialog from '@/components/Dialog';
import PaymentForm, { type Payment, type UserOption } from '@/components/PaymentForm';

interface Props {
    accountId: number;
    accountName: string;
    payment: Payment;
    users: UserOption[];
    /** The month on screen, `YYYY-MM`. */
    period: string;
}

/** Correcting and deleting the payment on an account's row. */
export default function PaymentActions({ accountId, accountName, payment, users, period }: Props) {
    const [editing, setEditing] = useState(false);
    const [deleting, setDeleting] = useState(false);
    const [processing, setProcessing] = useState(false);

    const url = `/accounts-payable/${accountId}/payments/${payment.id}`;

    function destroy() {
        router.delete(url, {
            preserveScroll: true,
            onStart: () => setProcessing(true),
            onFinish: () => {
                setProcessing(false);
                setDeleting(false);
            },
        });
    }

    return (
        <>
            <Button variant="outline" aria-label={`Edit payment of ${accountName}`} onClick={() => setEditing(true)}>
                Edit
            </Button>
            <Button variant="ghost" aria-label={`Delete payment of ${accountName}`} onClick={() => setDeleting(true)}>
                Delete payment
            </Button>

            <Dialog open={editing} title={`Edit payment of ${accountName}`} onClose={() => setEditing(false)}>
                <PaymentForm
                    action={url}
                    method="put"
                    payment={payment}
                    users={users}
                    period={period}
                    onClose={() => setEditing(false)}
                />
            </Dialog>
            <ConfirmDialog
                open={deleting}
                title="Delete payment"
                description={`Delete the payment of "${accountName}"? This can't be undone.`}
                confirmLabel="Delete"
                processing={processing}
                onConfirm={destroy}
                onClose={() => setDeleting(false)}
            />
        </>
    );
}
