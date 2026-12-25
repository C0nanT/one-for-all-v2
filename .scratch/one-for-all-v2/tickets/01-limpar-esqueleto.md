# 01: Limpar o esqueleto

> **Difficulty:** Standard: **suggested model:** Sonnet (Claude Code) / Sonnet (Cursor). Suggestion only, use whatever model you have to hand.

**Spec:** `../specs/01-fundacao-e-acesso.md` (visão geral: `../SPEC.md`)

**What to build:** O projeto sobe só com o que o One-for-All vai usar. Saem a página de boas-vindas, a rota de versão, o canal, o comando e o middleware de exemplo, e os drivers de Redis e SQS. O banco recém-criado não traz usuário com senha conhecida. Erros mostram uma página clara e a verificação de saúde continua pública.

**Seams:**

- Testes HTTP de feature sobre a aplicação completa, com PostgreSQL real isolado por teste

**Blocked by:** None (can start immediately)

Status: ready-for-agent

- [ ] Nenhum código de exemplo do esqueleto permanece, nem os testes que o cobriam
- [ ] Redis, SQS e o processo de fila não são necessários para rodar o ambiente de desenvolvimento
- [ ] O seeder padrão não cria usuário
- [ ] Página inexistente mostra a página de erro comum, com status 404 e sem detalhe técnico
- [ ] A verificação de saúde responde sem login, com teste
- [ ] Os comandos do CI passam localmente: formatação, clippy sem avisos, testes, typecheck, check e build do frontend
