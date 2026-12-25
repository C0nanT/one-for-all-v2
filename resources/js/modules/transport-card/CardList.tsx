import ActionsMenu from '@/shared/components/ActionsMenu';
import Button from '@/shared/components/Button';
import CardBalance from '@/modules/transport-card/CardBalance';
import type { Card } from '@/modules/transport-card/types';

interface Props {
    cards: Card[];
    onAdd: () => void;
    onEdit: (card: Card) => void;
    onDelete: (card: Card) => void;
}

export default function CardList({ cards, onAdd, onEdit, onDelete }: Props) {
    return cards.length > 0 ? (
        <ul className="grid grid-cols-1 gap-4 lg:grid-cols-2">
            {cards.map((card) => (
                <CardBlock key={card.id} card={card} onEdit={() => onEdit(card)} onDelete={() => onDelete(card)} />
            ))}
        </ul>
    ) : (
        <div className="flex flex-col items-center gap-4 rounded-xl border border-dashed bg-card p-10 text-center">
            <p className="text-sm text-muted-foreground">
                No transport cards yet. Add your first card to follow its balance.
            </p>
            <Button onClick={onAdd}>Add card</Button>
        </div>
    );
}

function CardBlock({ card, onEdit, onDelete }: { card: Card; onEdit: () => void; onDelete: () => void }) {
    return (
        <li className="flex flex-col gap-5 rounded-xl border bg-card p-6 text-card-foreground">
            <header className="flex items-start justify-between gap-3">
                <div className="flex min-w-0 flex-col gap-1">
                    <h2 className="text-lg font-semibold tracking-tight break-words">{card.name}</h2>
                    {card.description && (
                        <p className="text-sm break-words text-muted-foreground">{card.description}</p>
                    )}
                </div>
                <ActionsMenu
                    label={`Actions for ${card.name}`}
                    items={[
                        { label: 'Edit card', onSelect: onEdit },
                        { label: 'Delete card', onSelect: onDelete, destructive: true },
                    ]}
                />
            </header>
            <CardBalance key={[card.card_number, card.cpf, card.username].join('|')} card={card} />
            <dl className="mt-auto grid grid-cols-[auto_1fr] gap-x-4 gap-y-1 border-t pt-4 text-sm">
                <dt className="text-muted-foreground">Card number</dt>
                <dd className="break-all">{card.card_number}</dd>
                <dt className="text-muted-foreground">Username</dt>
                <dd className="break-all">{card.username}</dd>
            </dl>
        </li>
    );
}
