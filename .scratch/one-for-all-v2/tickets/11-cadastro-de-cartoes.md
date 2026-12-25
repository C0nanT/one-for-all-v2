# 11: Cadastro de cartões

> **Difficulty:** Heavy: **suggested model:** Opus (Claude Code) / Opus or the strongest reasoning model available (Cursor). Suggestion only, use whatever model you have to hand.

**Spec:** `../specs/03-cartao-de-transporte.md` (visão geral: `../SPEC.md`)

**What to build:** O operador cadastra, vê, edita e exclui cartões de transporte. A senha da Tacom fica criptografada e nunca volta à tela.

**Seams:**

- Testes HTTP de feature sobre a aplicação completa, com PostgreSQL real isolado por teste

**Blocked by:** `03-layout-menu-tema-avisos`

Status: ready-for-agent

- [ ] Cria com as regras de campo da spec; descrição é opcional; cartões repetidos são aceitos
- [ ] Lista por nome e mostra um convite quando não há cartões
- [ ] Número e CPF aceitam só dígitos e preservam zeros à esquerda
- [ ] A senha no banco não é legível e não aparece em nenhuma resposta, nem cifrada
- [ ] Editar sem senha mantém a anterior; senha vazia enviada ao servidor é recusada; descrição pode ser apagada
- [ ] A senha não é aparada
- [ ] Um cartão com senha ilegível no banco não derruba a lista, e editar a senha o conserta
- [ ] Excluir pede confirmação e é definitivo
- [ ] Testes e factories usam só dados fictícios
