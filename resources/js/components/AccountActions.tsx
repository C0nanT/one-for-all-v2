import { Form, router } from '@inertiajs/react';
import { useState } from 'react';

import Button from '@/components/Button';
import ConfirmDialog from '@/components/ConfirmDialog';
import Dialog from '@/components/Dialog';
import Field from '@/components/Field';

interface Props {
    accountId: number;
    accountName: string;
}

/** Renaming and deleting the account on a row. */
export default function AccountActions({ accountId, accountName }: Props) {
    const [renaming, setRenaming] = useState(false);
    const [deleting, setDeleting] = useState(false);
    const [processing, setProcessing] = useState(false);

    const url = `/accounts-payable/${accountId}`;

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
            <Button variant="outline" aria-label={`Rename ${accountName}`} onClick={() => setRenaming(true)}>
                Rename
            </Button>
            <Button variant="ghost" aria-label={`Delete account ${accountName}`} onClick={() => setDeleting(true)}>
                Delete account
            </Button>

            <Dialog open={renaming} title={`Rename ${accountName}`} onClose={() => setRenaming(false)}>
                <Form
                    action={url}
                    method="put"
                    options={{ preserveScroll: true }}
                    onSuccess={() => setRenaming(false)}
                    className="flex flex-col gap-4"
                >
                    {({ errors, processing }) => (
                        <>
                            <Field label="Name" error={errors.name}>
                                {(control) => (
                                    <input
                                        {...control}
                                        name="name"
                                        defaultValue={accountName}
                                        maxLength={80}
                                        required
                                        autoFocus
                                    />
                                )}
                            </Field>
                            <div className="flex justify-end gap-2">
                                <Button variant="outline" onClick={() => setRenaming(false)}>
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
                open={deleting}
                title="Delete account"
                description={`Delete "${accountName}"? It leaves every month, and what was already paid stays in the totals.`}
                confirmLabel="Delete"
                processing={processing}
                onConfirm={destroy}
                onClose={() => setDeleting(false)}
            />
        </>
    );
}
