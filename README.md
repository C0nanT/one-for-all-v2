# One-for-All v2

Controle de contas a pagar e de cartões de transporte para um só operador. É um monolito em [Laravel for Rust](https://laravel.com/rust/docs), com telas em Inertia, React, TypeScript e Tailwind, e PostgreSQL.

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
