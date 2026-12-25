# 09: Notas do mês

> **Difficulty:** Standard: **suggested model:** Sonnet (Claude Code) / Sonnet (Cursor). Suggestion only, use whatever model you have to hand.

**Spec:** `../specs/02-contas-a-pagar.md` (visão geral: `../SPEC.md`)

**What to build:** O operador registra gastos avulsos ligados a uma conta, com autor escolhido, vê os do mês e pode editar ou excluir.

**Seams:**

- Testes HTTP de feature sobre a aplicação completa, com PostgreSQL real isolado por teste

**Blocked by:** `08-renomear-e-excluir-conta`

Status: ready-for-human

- [x] Lista só as notas do mês da tela, da mais recente para a mais antiga, com ordem estável em datas iguais
- [x] Criar exige conta, autor, texto de até 1000 caracteres, valor com as regras de dinheiro e data válida
- [x] A data inicia em hoje no fuso de Brasília; o autor é escolhido no formulário
- [x] Editar altera só os campos enviados
- [x] Excluir é exclusão lógica e não pede confirmação; editar ou excluir nota já excluída dá 404
- [x] Criar nota em conta excluída, ou mover uma nota para ela, é recusado
- [x] Editar outro campo de nota cuja conta foi excluída funciona, mesmo reenviando a conta atual
- [x] Nota de conta excluída continua na lista, com o texto Deleted account
- [x] Notas não alteram total nem soma por pessoa
