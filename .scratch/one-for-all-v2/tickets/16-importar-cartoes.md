# 16: Importar cartões

> **Difficulty:** Heavy: **suggested model:** Opus (Claude Code) / Opus or the strongest reasoning model available (Cursor). Suggestion only, use whatever model you have to hand.

**Spec:** `../specs/04-importacao-v1.md` (visão geral: `../SPEC.md`)

**What to build:** O comando passa a trazer os cartões, com a senha da Tacom convertida da chave da v1 para a da v2, prontos para consultar saldo sem redigitar.

**Seams:**

- Execução direta do comando de importação, com PostgreSQL real
- Tacom simulada pelo cliente HTTP falso do framework

**Blocked by:** `15-importar-usuarios-contas-pagamentos-notas`, `13-cache-diario-e-atualizacao`

Status: ready-for-agent

- [ ] Um valor cifrado pelo Laravel PHP, com chave de teste, é decifrado corretamente
- [ ] A chave antiga vem de `APP_KEY_V1` e não entra na lista de chaves anteriores do framework
- [ ] Depois de importar, a Tacom falsa recebe a senha original
- [ ] Senha no formato serializado do PHP é extraída, inclusive com acento; senha comum parecida com esse formato não é alterada
- [ ] Chave errada ou senha ilegível interrompe, não grava nada e lista os ids de todos os cartões com problema
- [ ] Número ou CPF com caractere que não é dígito é importado como está, com aviso
- [ ] Cartões e saldos entram na conferência de destino vazio; saldos da v1 não são levados
- [ ] Cartões entram na simulação, no resumo e no ajuste das sequências
- [ ] A saída não contém senha, CPF nem número de cartão
