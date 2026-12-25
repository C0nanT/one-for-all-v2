import { Link } from '@inertiajs/react';

interface Props {
    error: {
        status: number;
        message: string;
    };
}

export default function Error({ error }: Props) {
    return (
        <main className="flex min-h-svh flex-col items-center justify-center gap-2 p-4 text-center">
            <h1 className="text-6xl font-semibold tracking-tight tabular-nums">{error.status}</h1>
            <p className="text-muted-foreground">{error.message}</p>
            <Link href="/" className="mt-4 text-sm font-medium text-primary hover:underline">
                Back to Dashboard
            </Link>
        </main>
    );
}
