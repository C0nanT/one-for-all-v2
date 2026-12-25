# 06: Resumo do mês

> **Difficulty:** Standard: **suggested model:** Sonnet (Claude Code) / Sonnet (Cursor). Suggestion only, use whatever model you have to hand.

**Spec:** `../specs/02-contas-a-pagar.md` (visão geral: `../SPEC.md`)

**What to build:** O operador vê quanto a casa gastou no mês e quanto cada pessoa pagou, com valor e barra de proporção.

**Seams:**

- Testes HTTP de feature sobre a aplicação completa, com PostgreSQL real isolado por teste

**Blocked by:** `05-registrar-pagamento`

Status: ready-for-agent

- [ ] O total soma todos os pagamentos do mês, exato nos centavos e sem misturar meses
- [ ] A soma por pessoa vai do maior para o menor e ignora pagamentos sem pagador
- [ ] A porcentagem é sobre a soma dos pagamentos com pagador
- [ ] Mês sem pagamento mostra total zero e nenhuma pessoa, sem divisão por zero
- [ ] O resumo muda junto com a lista ao trocar de mês e ao registrar pagamento
