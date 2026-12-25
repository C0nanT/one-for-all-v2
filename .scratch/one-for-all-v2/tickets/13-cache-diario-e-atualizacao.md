# 13: Cache diário e atualização

> **Difficulty:** Standard: **suggested model:** Sonnet (Claude Code) / Sonnet (Cursor). Suggestion only, use whatever model you have to hand.

**Spec:** `../specs/03-cartao-de-transporte.md` (visão geral: `../SPEC.md`)

**What to build:** O saldo do dia é reaproveitado e marcado como Cached. O operador força a atualização quando quiser e vê o horário real da consulta.

**Seams:**

- Testes HTTP de feature sobre a aplicação completa, com PostgreSQL real isolado por teste
- Tacom simulada pelo cliente HTTP falso do framework

**Blocked by:** `12-consultar-saldo-na-tacom`

Status: ready-for-agent

- [ ] A segunda consulta no dia não chama a Tacom e devolve os mesmos campos, inclusive titular e último uso
- [ ] Atualizar sempre chama a Tacom e muda o horário, mesmo com resposta idêntica
- [ ] O dia segue `America/Sao_Paulo`: às 22h o cache ainda vale; depois da meia-noite, não
- [ ] Há no máximo um saldo por cartão por dia, garantido no banco e gravado em uma única instrução
- [ ] Falha não grava saldo nem devolve o anterior
- [ ] Mudar número, CPF ou usuário apaga o saldo de hoje, e a tela busca de novo; mudar nome, descrição ou senha, não
- [ ] Excluir o cartão apaga seus saldos
- [ ] A resposta completa da Tacom não é guardada
- [ ] O botão de atualizar fica desabilitado durante a consulta, e o horário aparece no fuso de Brasília
