import type { Balance, BalanceState } from '@/modules/transport-card/types';

const UNAVAILABLE = 'Unable to fetch transport card balance. Please try again later.';
const SESSION_EXPIRED = 'Your session has expired. Reload the page to log in again.';

/** The header Laravel checks on a `fetch` that changes something. */
function csrfHeader(): Record<string, string> {
    const token = /(?:^|; )XSRF-TOKEN=([^;]*)/.exec(document.cookie)?.[1];

    return token ? { 'X-XSRF-TOKEN': decodeURIComponent(token) } : {};
}

/** A `refresh` asks Tacom even when there is a balance from today. */
export async function fetchBalance(cardId: number, refresh: boolean, signal: AbortSignal): Promise<BalanceState> {
    try {
        const response = await fetch(`/transport-card/${cardId}/balance`, {
            method: refresh ? 'PUT' : 'GET',
            headers: { Accept: 'application/json', ...(refresh && csrfHeader()) },
            signal,
        });

        if (response.ok) {
            return { status: 'loaded', balance: (await response.json()) as Balance };
        }

        if (response.status === 401 || response.status === 403) {
            return { status: 'failed', message: SESSION_EXPIRED };
        }

        if (response.status === 502 || response.status === 504) {
            const { message } = (await response.json()) as { message?: string };

            return { status: 'failed', message: message ?? UNAVAILABLE };
        }
    } catch {
        // No connection, or a proxy's answer that isn't JSON, reads the same to the operator.
    }

    return { status: 'failed', message: UNAVAILABLE };
}
