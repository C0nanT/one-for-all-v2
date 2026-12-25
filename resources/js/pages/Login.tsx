import { Form } from '@inertiajs/react';

import Button from '@/shared/components/Button';
import Field from '@/shared/components/Field';

export default function Login() {
    return (
        <main className="flex min-h-svh flex-col items-center justify-center gap-6 p-4">
            <p className="text-2xl font-semibold tracking-tight">One-for-All</p>
            <div className="flex w-full max-w-sm flex-col gap-6 rounded-xl border bg-card p-6 text-card-foreground">
                <header className="flex flex-col gap-1">
                    <h1 className="text-lg font-semibold tracking-tight">Log in</h1>
                    <p className="text-sm text-muted-foreground">
                        Use your email and password to access the application.
                    </p>
                </header>

                <Form action="/login" method="post" resetOnError={['password']} className="flex flex-col gap-4">
                    {({ errors, processing }) => (
                        <>
                            <Field label="Email" error={errors.email}>
                                {(control) => (
                                    <input
                                        {...control}
                                        name="email"
                                        type="email"
                                        autoComplete="email"
                                        placeholder="you@example.com"
                                        required
                                    />
                                )}
                            </Field>

                            <Field label="Password" error={errors.password}>
                                {(control) => (
                                    <input
                                        {...control}
                                        name="password"
                                        type="password"
                                        autoComplete="current-password"
                                        required
                                    />
                                )}
                            </Field>

                            <Button type="submit" disabled={processing}>
                                {processing ? 'Logging in…' : 'Log in'}
                            </Button>
                        </>
                    )}
                </Form>
            </div>
        </main>
    );
}
