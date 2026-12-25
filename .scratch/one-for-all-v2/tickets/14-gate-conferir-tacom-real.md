# 14: Conferir com a Tacom real

> **Difficulty:** Light: **suggested model:** Haiku (Claude Code) / claude-4.5-haiku-thinking (Cursor). Suggestion only, use whatever model you have to hand.

> **Gate:** human: cadastrar um cartão real pela tela, conferir o saldo, provocar uma falha e revisar o log

**Spec:** `../specs/03-cartao-de-transporte.md` (visão geral: `../SPEC.md`)

**What to build:** Confirmação de que o contrato da Tacom, levantado do código da v1, ainda vale, e de que nada sensível vai para o log.

**Seams:** None

**Blocked by:** `13-cache-diario-e-atualizacao`

Status: ready-for-agent

- [x] Um cartão real foi cadastrado, e o saldo confere com o do site ou aplicativo da Tacom
- [x] Atualizar mudou o horário; reabrir a tela mostrou Cached
- [x] Com a senha errada de propósito, apareceu a mensagem de erro no cartão
- [ ] O log dessa falha não contém senha, token, CPF nem número do cartão
- [ ] O cartão de teste foi excluído, para o banco estar vazio na importação

> Nota (25/12/2026): a conferência foi feita com os cartões reais já importados da v1, a pedido do operador. Não houve cartão de teste, e o banco estava vazio na importação.
