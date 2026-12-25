import { useForm } from '@inertiajs/react';
import { useState } from 'react';

import Button from '@/shared/components/Button';
import CardForm from '@/modules/transport-card/CardForm';
import CardList from '@/modules/transport-card/CardList';
import ConfirmDialog from '@/shared/components/ConfirmDialog';
import Dialog from '@/shared/components/Dialog';
import Icon from '@/shared/components/Icon';
import PageHeader from '@/shared/components/PageHeader';
import type { Card } from '@/modules/transport-card/types';

export default function TransportCard({ cards }: { cards: Card[] }) {
    const [adding, setAdding] = useState(false);
    const [editing, setEditing] = useState<Card>();
    const [deleting, setDeleting] = useState<Card>();
    const { delete: destroy, processing } = useForm();

    return (
        <>
            <PageHeader title="Transport card">
                {cards.length > 0 && (
                    <Button onClick={() => setAdding(true)}>
                        <Icon name="plus" />
                        Add card
                    </Button>
                )}
            </PageHeader>

            <CardList cards={cards} onAdd={() => setAdding(true)} onEdit={setEditing} onDelete={setDeleting} />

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
                onConfirm={() =>
                    destroy(`/transport-card/${deleting?.id}`, {
                        preserveScroll: true,
                        onFinish: () => setDeleting(undefined),
                    })
                }
                onClose={() => setDeleting(undefined)}
            />
        </>
    );
}
