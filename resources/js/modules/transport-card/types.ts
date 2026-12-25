export interface Card {
    id: number;
    name: string;
    description: string | null;
    username: string;
    card_number: string;
    cpf: string;
}

export interface Balance {
    balance: string;
    fetched_at: string;
    cached: boolean;
    holder_name: string | null;
}

export type BalanceState =
    | { status: 'loading' }
    | { status: 'loaded'; balance: Balance }
    | { status: 'failed'; message: string };
