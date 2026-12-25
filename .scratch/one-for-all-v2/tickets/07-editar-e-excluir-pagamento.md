# 07: Editar e excluir pagamento

> **Difficulty:** Standard: **suggested model:** Sonnet (Claude Code) / Sonnet (Cursor). Suggestion only, use whatever model you have to hand.

**Spec:** `../specs/02-contas-a-pagar.md` (visão geral: `../SPEC.md`)

**What to build:** O operador corrige valor, pagador ou mês de um pagamento, ou o exclui para a conta voltar a não paga.

**Seams:**

- Testes HTTP de feature sobre a aplicação completa, com PostgreSQL real isolado por teste

**Blocked by:** `05-registrar-pagamento`

Status: ready-for-agent

- [ ] O formulário de edição abre preenchido e envia todos os campos, com as mesmas validações do registro
- [ ] Salvar mantendo o mês funciona; mudar para mês ocupado pela mesma conta dá erro no período
- [ ] Mudar o valor para zero permite tirar o pagador
- [ ] Pagamento acessado por outra conta dá 404, ao editar e ao excluir; conta excluída também
- [ ] Excluir pede confirmação e apaga o registro de vez
- [ ] Depois de excluir, a conta volta a Unpaid e aceita novo pagamento no mesmo mês
- [ ] Lista e resumo refletem a mudança, sem sair do mês da tela
