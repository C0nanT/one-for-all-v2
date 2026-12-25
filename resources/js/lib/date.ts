const monthAndYear = new Intl.DateTimeFormat('pt-BR', { month: 'long', year: 'numeric', timeZone: 'UTC' });

/** `"2026-02"` becomes `fevereiro de 2026`. */
export function formatMonth(period: string) {
    return monthAndYear.format(new Date(`${period}-01T00:00:00Z`));
}

/** `"2026-02-10"` becomes `10/02/2026`, and `"2026-02"` becomes `02/2026`. */
export function shortDate(date: string) {
    return date.split('-').reverse().join('/');
}
