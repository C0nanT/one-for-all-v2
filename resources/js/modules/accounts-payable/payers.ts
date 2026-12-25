import type { UserOption } from '@/modules/accounts-payable/types';

const colors = [
    { solid: 'bg-chart-1', soft: 'bg-chart-1/30 dark:bg-chart-1/45' },
    { solid: 'bg-chart-2', soft: 'bg-chart-2/30 dark:bg-chart-2/45' },
    { solid: 'bg-chart-3', soft: 'bg-chart-3/30 dark:bg-chart-3/45' },
    { solid: 'bg-chart-4', soft: 'bg-chart-4/30 dark:bg-chart-4/45' },
    { solid: 'bg-chart-5', soft: 'bg-chart-5/30 dark:bg-chart-5/45' },
];

/** Follows the list of users, so a person keeps their color whoever paid more in the month. */
export function payerColor(users: UserOption[], payerId: number) {
    const index = users.findIndex((user) => user.id === payerId);

    return colors[Math.max(index, 0) % colors.length];
}
