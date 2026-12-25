# 10: Dashboard

> **Difficulty:** Standard: **suggested model:** Sonnet (Claude Code) / Sonnet (Cursor). Suggestion only, use whatever model you have to hand.

**Spec:** `../specs/02-contas-a-pagar.md` (visão geral: `../SPEC.md`)

**What to build:** Ao entrar, o operador vê um gráfico de rosca com as contas do mês anterior pagas, não pagas e sem cobrança, e clica para ir a Contas a pagar.

**Seams:**

- Testes HTTP de feature sobre a aplicação completa, com PostgreSQL real isolado por teste

**Blocked by:** `08-renomear-e-excluir-conta`

Status: ready-for-agent

- [x] Usa o mês anterior com o mesmo cálculo da tela de contas, nunca antes de 09/2025
- [x] Sem contas excluídas, a soma dos três números é igual ao total de contas
- [x] Conta excluída com pagamento conta em paga ou sem cobrança e sai do total de ativas; não pagas nunca fica negativo
- [x] A soma aparece no centro, e a legenda traz nome e número de cada fatia
- [x] Clicar leva a Contas a pagar
- [x] Sem contas no período, mostra uma mensagem em vez do gráfico
- [ ] Legível nos dois temas, em conferência manual
