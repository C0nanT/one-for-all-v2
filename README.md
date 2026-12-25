# One-for-All v2

Vários projetos em um só lugar. Monolito em [Laravel for Rust](https://laravel.com/rust/docs), com Inertia, React, TypeScript, Tailwind e PostgreSQL.

## Ambiente local

Requisitos: [Laravel CLI](https://laravel.com/rust/docs/installation), Rust 1.99 ou mais novo, Node.js 24 e PostgreSQL.

Na primeira vez, prepare o projeto e ajuste `DATABASE_URL` no `.env`:

```sh
cp .env.example .env
npm ci
laravel key:generate
```

Crie as tabelas:

```sh
laravel migrate
```

Inicie a aplicação:

```sh
laravel dev
```

Ela abre em <http://localhost:8000>, ou na porta definida em `SERVER_PORT`.
