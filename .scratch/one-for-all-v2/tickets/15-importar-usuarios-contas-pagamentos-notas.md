# 15: Importar usuários, contas, pagamentos e notas

> **Difficulty:** Heavy: **suggested model:** Opus (Claude Code) / Opus or the strongest reasoning model available (Cursor). Suggestion only, use whatever model you have to hand.

**Spec:** `../specs/04-importacao-v1.md` (visão geral: `../SPEC.md`)

**What to build:** Um comando lê o banco da v1 e preenche a v2 vazia com usuários, contas, pagamentos e notas. Pode ser simulado, grava tudo ou nada e mostra um resumo comparável com a v1. Cartões ficam para o próximo ticket.

**Seams:**

- Execução direta do comando de importação, com PostgreSQL real
- Testes HTTP de feature sobre a aplicação completa, com PostgreSQL real isolado por teste

**Blocked by:** `09-notas`

Status: ready-for-agent

- [ ] O isolamento dos testes com duas conexões foi verificado na documentação antes de escrevê-los
- [ ] Origem lida por `V1_DATABASE_URL`, em modo somente leitura
- [ ] Ids, valores, períodos, exclusões lógicas e datas de criação e alteração iguais aos da origem
- [ ] Usuário importado entra com a senha antiga
- [ ] O total de um mês com conta excluída é igual ao da origem
- [ ] Destino não vazio é recusado sem gravar nada
- [ ] A simulação faz as conferências e não grava nada
- [ ] Falha no meio ou divergência no resumo desfaz tudo e devolve código de erro
- [ ] Pagamento fora do dia 01 interrompe e informa o id; pagamento com exclusão lógica é ignorado e informado
- [ ] O resumo traz contagens por tabela e total de pagamentos por mês nos dois bancos
- [ ] Criar registro depois da importação funciona em todas as tabelas, inclusive as que ficaram vazias
- [ ] A saída não contém senha nem hash
