# 03: Layout, menu, tema e avisos

> **Difficulty:** Standard: **suggested model:** Sonnet (Claude Code) / Sonnet (Cursor). Suggestion only, use whatever model you have to hand.

**Spec:** `../specs/01-fundacao-e-acesso.md` (visão geral: `../SPEC.md`)

**What to build:** O operador logado navega por uma barra lateral entre Dashboard, Contas a pagar e Cartão de transporte, troca o tema e sai, no computador e no celular. Ações mostram avisos temporários. As páginas dos módulos existem vazias e protegidas, para as specs 02 e 03 preencherem.

**Seams:**

- Testes HTTP de feature sobre a aplicação completa, com PostgreSQL real isolado por teste

**Blocked by:** `02-login-logout-e-protecao`

Status: ready-for-agent

- [x] Menu com Dashboard, Contas a pagar, Cartão de transporte, tema e sair, com a página atual destacada
- [x] As páginas `/`, `/accounts-payable` e `/transport-card` exigem login, com teste para cada uma
- [x] Barra lateral recolhível em tela pequena
- [x] Paleta clara e escura da v1; componentes escritos em React
- [x] Tema salvo no `localStorage`, chave `theme`; a primeira visita segue o sistema; não pisca ao carregar
- [x] Avisos de sucesso e erro usam o flash do Inertia e somem sozinhos
- [x] Ação que falha por sessão ou token CSRF vencido avisa que a sessão expirou
- [x] Botões de envio ficam desabilitados durante a ação
- [ ] Conferência manual: tema, celular, e sessão mantida ao reabrir o navegador
