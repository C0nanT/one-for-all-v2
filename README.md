# One-for-All v2

Several projects in one place. A monolith in [Laravel for Rust](https://laravel.com/rust/docs), with Inertia, React, TypeScript, Tailwind, and PostgreSQL.

## Local environment

Requirements: [Laravel CLI](https://laravel.com/rust/docs/installation), Rust 1.99 or newer, Node.js 24, and PostgreSQL.

The first time, set up the project and adjust `DATABASE_URL` in `.env`:

```sh
cp .env.example .env
npm ci
laravel key:generate
```

Create the tables:

```sh
laravel migrate
```

Start the application:

```sh
laravel dev
```

It opens at <http://localhost:8000>, or on the port set in `SERVER_PORT`.
