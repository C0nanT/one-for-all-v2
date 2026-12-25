# 05: Registrar pagamento

> **Difficulty:** Standard: **suggested model:** Sonnet (Claude Code) / Sonnet (Cursor). Suggestion only, use whatever model you have to hand.

**Spec:** `../specs/02-contas-a-pagar.md` (visão geral: `../SPEC.md`)

**What to build:** O operador clica em Pagar, informa valor, pagador e mês, e a conta passa a Paid ou No charge, descendo na lista.

**Seams:**

- Testes HTTP de feature sobre a aplicação completa, com PostgreSQL real isolado por teste

**Blocked by:** `04-contas-do-mes`

Status: ready-for-human

- [x] Pagamento do dia 15 é gravado no dia 01 do mês
- [x] Segundo pagamento da conta no mesmo mês dá `The period has already been taken.` no período
- [x] A restrição única existe no banco, e a violação dela vira erro de validação, não 500
- [x] Valor positivo sem pagador é recusado; zero sem pagador vira `paid_zero`; zero com pagador grava o pagador
- [x] Valor ausente, negativo, com três casas decimais ou acima de 999.999.999.999,99 é recusado; pagador inexistente também
- [x] Período ausente, vazio ou inválido dá erro no campo e não grava nada
- [x] Pagar conta inexistente ou excluída dá 404
- [x] A lista mostra as sem pagamento primeiro, depois as demais, cada grupo por nome
- [x] Dinheiro chega à tela como texto decimal, sem ponto flutuante nos cálculos
- [x] Campo de dinheiro: `150050` vira `R$ 1.500,50`, até 14 dígitos
- [x] Campo vazio bloqueia o envio; zero digitado desabilita o pagador e o envia nulo
- [x] O formulário inicia com o mês da tela e o primeiro usuário; os anos vão de 2025 até o maior entre o atual e o da tela; em 2025, só de setembro em diante
- [x] A lista de pagadores traz todos os usuários por nome, só com id, nome e e-mail
