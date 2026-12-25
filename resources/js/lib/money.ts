/** Money is handled as decimal text (`"1500.50"`) and as typed digits (`"150050"`), never as a float. */

export const MAX_MONEY_DIGITS = 14;

/** `"1500.50"` becomes `R$ 1.500,50`. */
export function formatMoney(amount: string) {
    const [whole, cents] = amount.split('.');

    return `R$ ${whole.replace(/\B(?=(\d{3})+$)/g, '.')},${(cents ?? '').padEnd(2, '0')}`;
}

/** The last two digits are the cents. No digits means no amount, which is not zero. */
export function digitsToAmount(digits: string) {
    if (digits === '') {
        return '';
    }

    const padded = digits.padStart(3, '0');

    return `${padded.slice(0, -2)}.${padded.slice(-2)}`;
}

export function amountToDigits(amount: string) {
    return amount.replace('.', '').replace(/^0+(?=\d)/, '');
}

/** The digits after the field showing `digits` was edited to read `text`. */
export function typedDigits(digits: string, text: string) {
    const typed = text.replace(/\D/g, '');
    const significant = typed.replace(/^0+/, '');

    if (significant.length > MAX_MONEY_DIGITS) {
        return digits;
    }

    if (significant !== '' || typed === '') {
        return significant;
    }

    // Only zeros are left: erasing empties the field, typing a zero means zero.
    const shown = digitsToAmount(digits).replace('.', '');

    return typed.length === shown.length - 1 ? '' : '0';
}
