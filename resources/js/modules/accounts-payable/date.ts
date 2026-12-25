/** `"2026-02-10"` becomes `10/02/2026`, and `"2026-02"` becomes `02/2026`. */
export function shortDate(date: string) {
    return date.split('-').reverse().join('/');
}
