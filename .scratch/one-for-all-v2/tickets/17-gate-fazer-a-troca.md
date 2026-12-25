# 17: Fazer a troca da v1 para a v2

> **Difficulty:** Heavy: **suggested model:** Opus (Claude Code) / Opus or the strongest reasoning model available (Cursor). Suggestion only, use whatever model you have to hand.

> **Gate:** human: importar os dados reais, comparar com a v1 e trocar as senhas

**Spec:** `../specs/04-importacao-v1.md` (visão geral: `../SPEC.md`)

**What to build:** Os dados reais passam para a v2 e o operador começa a usá-la. A cópia da v1 já está no banco `one_for_all_v1` do PostgreSQL compartilhado, restaurada do backup de 25/12/2026.

**Seams:** None

**Blocked by:** `16-importar-cartoes`, `10-dashboard`

Status: ready-for-agent

- [ ] Se houve lançamento na v1 depois de 25/12/2026, um backup novo foi feito, conferido e restaurado em `one_for_all_v1`
- [ ] O `APP_KEY` da v1 está guardado fora do projeto
- [ ] O banco da v2 tem as migrations e está vazio, sem seeders e sem dados de teste
- [ ] A simulação passou sem erro, e a importação foi executada
- [ ] Três meses foram comparados com a v1: total, soma por pessoa e notas
- [ ] O saldo de cada cartão foi consultado com sucesso
- [ ] As senhas dos dois usuários vindos do seeder da v1 foram trocadas
- [ ] `V1_DATABASE_URL` e `APP_KEY_V1` saíram do ambiente
