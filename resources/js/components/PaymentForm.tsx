import { Form } from '@inertiajs/react';
import { useState } from 'react';

import Button from '@/components/Button';
import Field from '@/components/Field';
import MoneyField from '@/components/MoneyField';
import { amountToDigits } from '@/lib/money';

export interface UserOption {
    id: number;
    name: string;
    email: string;
}

export interface Payment {
    id: number;
    /** Decimal text */
    amount: string;
    payer: { id: number; name: string } | null;
    /** `YYYY-MM` */
    period: string;
}

interface Props {
    action: string;
    method: 'post' | 'put';
    users: UserOption[];
    /** The month on screen, `YYYY-MM`. */
    period: string;
    /** The payment being corrected. Without it the form starts blank. */
    payment?: Payment;
    onClose: () => void;
}

const FIRST_YEAR = 2025;
/** In the first year, the screens start in September. */
const FIRST_MONTH = 9;

const monthName = new Intl.DateTimeFormat('pt-BR', { month: 'long', timeZone: 'UTC' });
const currentYear = () =>
    Number(new Intl.DateTimeFormat('en-US', { year: 'numeric', timeZone: 'America/Sao_Paulo' }).format());

export default function PaymentForm({ action, method, users, period, payment, onClose }: Props) {
    const [digits, setDigits] = useState(payment ? amountToDigits(payment.amount) : '');
    const [payerId, setPayerId] = useState(String((payment ? payment.payer?.id : users[0]?.id) ?? ''));
    const [initialYear, initialMonth] = (payment?.period ?? period).split('-').map(Number);
    const [year, setYear] = useState(initialYear);
    const [month, setMonth] = useState(initialMonth);

    const noCharge = digits === '0';
    const [screenYear] = period.split('-').map(Number);
    // The month the form opens on is always offered, even one from before the screens' first.
    const firstYear = Math.min(FIRST_YEAR, initialYear);
    const lastYear = Math.max(currentYear(), screenYear, initialYear);
    const years = Array.from({ length: lastYear - firstYear + 1 }, (_, index) => firstYear + index);
    const firstMonthOf = (of: number) =>
        of === FIRST_YEAR ? Math.min(FIRST_MONTH, of === initialYear ? initialMonth : FIRST_MONTH) : 1;
    const months = Array.from({ length: 13 - firstMonthOf(year) }, (_, index) => firstMonthOf(year) + index);

    function changeYear(next: number) {
        setYear(next);
        setMonth((current) => Math.max(current, firstMonthOf(next)));
    }

    return (
        <Form
            action={action}
            method={method}
            options={{ preserveScroll: true }}
            onSuccess={onClose}
            className="flex flex-col gap-4"
        >
            {({ errors, processing }) => (
                <>
                    <MoneyField
                        label="Amount"
                        name="amount"
                        digits={digits}
                        onChange={setDigits}
                        error={errors.amount}
                        autoFocus
                    />
                    <Field label="Payer" error={errors.payer_id}>
                        {(control) => (
                            <select
                                {...control}
                                value={noCharge ? '' : payerId}
                                onChange={(event) => setPayerId(event.target.value)}
                                disabled={noCharge}
                                required
                            >
                                <option value="" disabled>
                                    {noCharge ? 'No charge' : 'Choose a payer'}
                                </option>
                                {users.map((user) => (
                                    <option key={user.id} value={user.id}>
                                        {user.name}
                                    </option>
                                ))}
                            </select>
                        )}
                    </Field>
                    {/* A disabled select sends nothing, so the empty payer is sent from here. */}
                    <input type="hidden" name="payer_id" value={noCharge ? '' : payerId} />
                    <div className="grid grid-cols-2 gap-3">
                        <Field label="Month" error={errors.period}>
                            {(control) => (
                                <select
                                    {...control}
                                    value={month}
                                    onChange={(event) => setMonth(Number(event.target.value))}
                                >
                                    {months.map((option) => (
                                        <option key={option} value={option}>
                                            {monthName.format(Date.UTC(2000, option - 1))}
                                        </option>
                                    ))}
                                </select>
                            )}
                        </Field>
                        <Field label="Year">
                            {(control) => (
                                <select
                                    {...control}
                                    value={year}
                                    onChange={(event) => changeYear(Number(event.target.value))}
                                >
                                    {years.map((option) => (
                                        <option key={option} value={option}>
                                            {option}
                                        </option>
                                    ))}
                                </select>
                            )}
                        </Field>
                    </div>
                    <input type="hidden" name="period" value={`${year}-${String(month).padStart(2, '0')}`} />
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
