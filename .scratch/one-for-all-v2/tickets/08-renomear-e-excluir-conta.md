# 08: Renomear e excluir conta

> **Difficulty:** Standard: **suggested model:** Sonnet (Claude Code) / Sonnet (Cursor). Suggestion only, use whatever model you have to hand.

**Spec:** `../specs/02-contas-a-pagar.md` (visão geral: `../SPEC.md`)

**What to build:** O operador renomeia uma conta ou a exclui com confirmação. A conta some da lista, mas o histórico de valores não muda.

**Seams:**

- Testes HTTP de feature sobre a aplicação completa, com PostgreSQL real isolado por teste

**Blocked by:** `06-resumo-do-mes`

Status: ready-for-human

- [x] Renomear exige nome de até 80 caracteres e mantém pagamentos e status
- [x] Excluir pede confirmação e é exclusão lógica
- [x] Conta excluída some de todos os meses, e seus pagamentos continuam no total e na soma por pessoa
- [x] Renomear, pagar ou excluir de novo uma conta excluída dá 404
