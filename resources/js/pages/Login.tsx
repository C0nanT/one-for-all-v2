import { Form } from '@inertiajs/react';

const inputClasses =
    'rounded-md border border-slate-300 bg-white px-3 py-2 text-sm focus-visible:outline-2 focus-visible:outline-blue-600 aria-invalid:border-red-600';

export default function Login() {
    return (
        <main className="flex min-h-svh items-center justify-center bg-slate-50 p-4 text-slate-950">
            <div className="flex w-full max-w-md flex-col gap-6 rounded-xl border border-slate-200 bg-white p-6 shadow-sm">
                <header className="flex flex-col gap-1">
                    <h1 className="text-lg font-semibold">Log in</h1>
                    <p className="text-sm text-slate-600">Use your email and password to access the application.</p>
                </header>

                <Form action="/login" method="post" resetOnError={['password']} className="flex flex-col gap-4">
                    {({ errors, processing }) => (
                        <>
                            <div className="flex flex-col gap-2">
                                <label htmlFor="email" className="text-sm font-medium">
                                    Email
                                </label>
                                <input
                                    id="email"
                                    name="email"
                                    type="email"
                                    autoComplete="email"
                                    placeholder="you@example.com"
                                    required
                                    aria-invalid={Boolean(errors.email)}
                                    aria-describedby={errors.email ? 'email-error' : undefined}
                                    className={inputClasses}
                                />
                                {errors.email && (
                                    <p id="email-error" role="alert" className="text-sm text-red-600">
                                        {errors.email}
                                    </p>
                                )}
                            </div>

                            <div className="flex flex-col gap-2">
                                <label htmlFor="password" className="text-sm font-medium">
                                    Password
                                </label>
                                <input
                                    id="password"
                                    name="password"
                                    type="password"
                                    autoComplete="current-password"
                                    required
                                    aria-invalid={Boolean(errors.password)}
                                    aria-describedby={errors.password ? 'password-error' : undefined}
                                    className={inputClasses}
                                />
                                {errors.password && (
                                    <p id="password-error" role="alert" className="text-sm text-red-600">
                                        {errors.password}
                                    </p>
                                )}
                            </div>

                            <button
                                type="submit"
                                disabled={processing}
                                className="rounded-md bg-blue-600 px-3 py-2 text-sm font-medium text-white hover:bg-blue-700 disabled:opacity-50"
                            >
                                {processing ? 'Logging in…' : 'Log in'}
                            </button>
                        </>
                    )}
                </Form>
            </div>
        </main>
    );
}
