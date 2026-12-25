# 12: Consultar saldo na Tacom

> **Difficulty:** Heavy: **suggested model:** Opus (Claude Code) / Opus or the strongest reasoning model available (Cursor). Suggestion only, use whatever model you have to hand.

**Spec:** `../specs/03-cartao-de-transporte.md` (visão geral: `../SPEC.md`)

**What to build:** Ao abrir a tela, cada cartão busca o próprio saldo na Tacom e mostra valor, titular e horário. Se um falhar, mostra a mensagem com opção de tentar de novo, e os outros seguem normais. Ainda sem cache.

**Seams:**

- Testes HTTP de feature sobre a aplicação completa, com PostgreSQL real isolado por teste
- Tacom simulada pelo cliente HTTP falso do framework

**Blocked by:** `11-cadastro-de-cartoes`

Status: ready-for-human

- [x] A página abre sem esperar a Tacom, e os saldos são buscados em paralelo, um pedido por cartão
- [x] A Tacom falsa recebe usuário, senha original, número e CPF com zeros à esquerda, nas duas chamadas descritas na spec
- [x] Saldo em número ou em texto é aceito; número externo ausente usa o cadastrado; titular e último uso ausentes viram nulos
- [x] Login recusado, resposta sem token, sem saldo ou com saldo não numérico, falha de conexão e senha ilegível dão 502, com a mensagem genérica da spec
- [x] Tempo esgotado, com limite de 15 segundos por chamada, dá 504 com mensagem própria
- [x] Cartão inexistente dá 404; sem sessão, a consulta dá 401 em JSON
- [x] A URL base vem de `TACOM_BASE_URL`, com o padrão da spec
- [x] A falha registra id do cartão, etapa e status
- [x] Senha, token, CPF e número do cartão não aparecem em log, rastro ou mensagem de erro; a URL da consulta é ocultada
- [x] Com um cartão de senha ilegível, os outros continuam mostrando saldo
