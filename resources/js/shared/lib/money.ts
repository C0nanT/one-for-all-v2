/** Money is handled as decimal text (`"1500.50"`), never as a float. */

/** `"1500.50"` becomes `R$ 1.500,50`. */
export function formatMoney(amount: string) {
    const [whole, cents] = amount.split('.');

    return `R$ ${whole.replace(/\B(?=(\d{3})+$)/g, '.')},${(cents ?? '').padEnd(2, '0')}`;
}
