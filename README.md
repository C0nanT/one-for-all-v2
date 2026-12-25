# One-for-All v2

Controle de contas a pagar e de cartões de transporte para um só operador. É um monolito em [Laravel for Rust](https://laravel.com/rust/docs), com telas em Inertia, React, TypeScript e Tailwind, e PostgreSQL.

## Ambiente local

Requisitos: Rust 1.99 ou mais novo, Node.js 24 e PostgreSQL.

```sh
cp .env.example .env
npm ci
cargo run -- key:generate
cargo run -- migrate
npm run dev
```

Antes de migrar, ajuste `DATABASE_URL` no `.env`. A aplicação abre em <http://localhost:8000>, e `/up` responde se ela está no ar.

`SESSION_LIFETIME=43200` mantém o operador logado por até 30 dias sem uso. Um `.env` antigo com outro valor precisa ser atualizado.

## Usuários

Não há cadastro: usuários são criados e alterados por SQL. Os exemplos usam dados fictícios.

A extensão `pgcrypto` gera o hash da senha. Ative-a uma vez por banco, com um usuário do PostgreSQL que tenha permissão:

```sql
CREATE EXTENSION IF NOT EXISTS pgcrypto;
```

A senha pode ter até 72 bytes. Grave o e-mail em minúsculas, porque o login converte o e-mail digitado antes de procurar o usuário.

### Criar usuário

```sql
INSERT INTO users (name, email, password, created_at, updated_at)
VALUES (
    'Fulano de Tal',
    lower('fulano@example.com'),
    crypt('senha-ficticia-123', gen_salt('bf', 12)),
    now(),
    now()
);
```

### Trocar senha

```sql
UPDATE users
SET password = crypt('outra-senha-ficticia-456', gen_salt('bf', 12)),
    updated_at = now()
WHERE email = lower('fulano@example.com');
```

A troca encerra todas as sessões desse usuário. Não é preciso apagar nada na tabela `sessions`.

Esses comandos levam a senha em texto. Evite que ela fique no histórico do cliente SQL ou nos logs do banco.

## Importar dados da v1

O comando lê o banco da v1, somente leitura, e preenche o banco vazio da v2 com usuários, contas, pagamentos, notas e cartões. Ele grava tudo ou nada.

1. Aponte `V1_DATABASE_URL` no `.env` para uma cópia restaurada do banco da v1.
2. Copie o `APP_KEY` da v1, com o prefixo `base64:`, para `APP_KEY_V1`. Não o coloque em `APP_PREVIOUS_KEYS`: ele passaria a valer também para cookies e sessões.
3. Rode as migrations no banco da v2, sem seeders.
4. Simule, corrija na cópia o que for apontado e importe:

```sh
cargo run -- v1:import --dry-run
cargo run -- v1:import
```

A simulação faz as mesmas conferências e o mesmo resumo, e desfaz a gravação no fim. Depois da importação, remova `V1_DATABASE_URL` e `APP_KEY_V1` do `.env`.

O e-mail é importado como está. Se o comando avisar que um usuário tem maiúsculas no e-mail, converta-o para minúsculas na v2, ou ele não consegue entrar.

A senha da Tacom de cada cartão é decifrada com `APP_KEY_V1` e gravada com o `APP_KEY` da v2, que precisa continuar o mesmo depois. Se alguma senha não puder ser lida, nada é importado e o comando lista os ids de todos os cartões com problema. Se forem todos, a chave provavelmente está errada.

Número ou CPF com caracteres que não são dígitos é importado como está, com um aviso, e precisa ser corrigido na próxima edição do cartão. Os saldos da v1 não são importados: a v2 consulta a Tacom de novo.

## Verificações

```sh
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo test
npm run types:check
npm run check
npm run build
```

Os testes usam o PostgreSQL de `DATABASE_URL`, em bancos isolados.
