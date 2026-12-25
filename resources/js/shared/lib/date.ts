const monthAndYear = new Intl.DateTimeFormat('pt-BR', { month: 'long', year: 'numeric', timeZone: 'UTC' });

/** `"2026-02"` becomes `fevereiro de 2026`. */
export function formatMonth(period: string) {
    return monthAndYear.format(new Date(`${period}-01T00:00:00Z`));
}
