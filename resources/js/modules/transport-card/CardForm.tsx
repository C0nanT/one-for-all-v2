import { Form } from '@inertiajs/react';

import Button from '@/shared/components/Button';
import Field from '@/shared/components/Field';
import type { Card } from '@/modules/transport-card/types';

export default function CardForm({ card, onClose }: { card?: Card; onClose: () => void }) {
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
