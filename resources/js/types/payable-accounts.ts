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

export interface Account {
    id: number;
    name: string;
    status: 'unpaid' | 'paid' | 'paid_zero';
    payment: Payment | null;
}

export interface Note {
    id: number;
    payable_account_id: number;
    /** `null` when the account was deleted. */
    account_name: string | null;
    author: { id: number; name: string };
    text: string;
    /** Decimal text */
    amount: string;
    /** `YYYY-MM-DD` */
    date: string;
}

export interface Summary {
    total: string;
    payers: {
        id: number;
        name: string;
        amount: string;
        /** `0.0` to `100.0` */
        percentage: string;
    }[];
}

/** How the accounts stand in one month. */
export interface Counts {
    paid: number;
    unpaid: number;
    paid_zero: number;
}
