# 07: Editar e excluir pagamento

> **Difficulty:** Standard: **suggested model:** Sonnet (Claude Code) / Sonnet (Cursor). Suggestion only, use whatever model you have to hand.

**Spec:** `../specs/02-contas-a-pagar.md` (visão geral: `../SPEC.md`)

**What to build:** O operador corrige valor, pagador ou mês de um pagamento, ou o exclui para a conta voltar a não paga.

**Seams:**

- Testes HTTP de feature sobre a aplicação completa, com PostgreSQL real isolado por teste

**Blocked by:** `05-registrar-pagamento`

Status: ready-for-human

- [x] O formulário de edição abre preenchido e envia todos os campos, com as mesmas validações do registro
- [x] Salvar mantendo o mês funciona; mudar para mês ocupado pela mesma conta dá erro no período
- [x] Mudar o valor para zero permite tirar o pagador
- [x] Pagamento acessado por outra conta dá 404, ao editar e ao excluir; conta excluída também
- [x] Excluir pede confirmação e apaga o registro de vez
- [x] Depois de excluir, a conta volta a Unpaid e aceita novo pagamento no mesmo mês
- [x] Lista e resumo refletem a mudança, sem sair do mês da tela
