import Field from '@/shared/components/Field';
import { digitsToAmount, typedDigits } from '@/modules/accounts-payable/money';
import { formatMoney } from '@/shared/lib/money';

interface Props {
    label: string;
    /** The form field, submitted as decimal text. */
    name: string;
    /** What was typed, without formatting: empty is no amount, `"0"` is zero. */
    digits: string;
    onChange: (digits: string) => void;
    error?: string;
    autoFocus?: boolean;
}

export default function MoneyField({ label, name, digits, onChange, error, autoFocus }: Props) {
    const amount = digitsToAmount(digits);

    return (
        <Field label={label} error={error}>
            {(control) => (
                <>
                    <input
                        {...control}
                        value={amount && formatMoney(amount)}
                        onChange={(event) => onChange(typedDigits(digits, event.target.value))}
                        placeholder="R$ 0,00"
                        inputMode="numeric"
                        autoComplete="off"
                        autoFocus={autoFocus}
                        required
                    />
                    <input type="hidden" name={name} value={amount} />
                </>
            )}
        </Field>
    );
}
