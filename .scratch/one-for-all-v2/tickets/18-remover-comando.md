# 18: Remover o comando de importação

> **Difficulty:** Light: **suggested model:** Haiku (Claude Code) / claude-4.5-haiku-thinking (Cursor). Suggestion only, use whatever model you have to hand.

**Spec:** `../specs/04-importacao-v1.md` (visão geral: `../SPEC.md`)

**What to build:** Com a troca concluída, o código da importação sai do projeto. O banco e o backup da v1 não são tocados.

**Seams:** None

**Blocked by:** `17-gate-fazer-a-troca`

Status: ready-for-agent

- [ ] Saíram o comando, a segunda conexão, as variáveis da v1 no exemplo de ambiente, os testes e as fixtures da importação
- [ ] Nenhuma dependência usada só pela importação permanece
- [ ] Os comandos do CI passam
