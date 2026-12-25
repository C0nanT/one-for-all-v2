# 04: Contas do mês

> **Difficulty:** Standard: **suggested model:** Sonnet (Claude Code) / Sonnet (Cursor). Suggestion only, use whatever model you have to hand.

**Spec:** `../specs/02-contas-a-pagar.md` (visão geral: `../SPEC.md`)

**What to build:** O operador abre Contas a pagar no mês anterior, vê todas as contas como não pagas, navega entre os meses e cria uma conta nova, que aparece em todos eles.

**Seams:**

- Testes HTTP de feature sobre a aplicação completa, com PostgreSQL real isolado por teste

**Blocked by:** `03-layout-menu-tema-avisos`

Status: ready-for-agent

- [ ] Sem período, abre o mês anterior em `America/Sao_Paulo`, nunca antes de 09/2025; janeiro volta para dezembro
- [ ] Entre 21h e meia-noite de Brasília, no último dia do mês, o mês ainda é o de Brasília
- [ ] `2026-02`, `2026-02-15` e `01-02-2026` levam a fevereiro; as telas usam só `YYYY-MM`
- [ ] Período inválido na página dá 422
- [ ] O mês fica no endereço e sobrevive a recarregar; o nome do mês aparece em português
- [ ] Botão de mês anterior desabilitado em 09/2025; o servidor não recusa meses anteriores; sem limite para o futuro
- [ ] Criar conta exige nome de até 80 caracteres e aceita nome repetido
- [ ] Contas em ordem de nome e depois de id, com status Unpaid
- [ ] A tabela de contas já tem exclusão lógica, e a listagem ignora as excluídas
- [ ] Seeder das 13 contas da spec cria apenas as que faltam e não roda por padrão em banco importado
- [ ] A leitura de período e o cálculo de mês atual são únicos e reutilizáveis pelos próximos tickets
