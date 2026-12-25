# 02: Login, logout e proteção de páginas

> **Difficulty:** Heavy: **suggested model:** Opus (Claude Code) / Opus or the strongest reasoning model available (Cursor). Suggestion only, use whatever model you have to hand.

**Spec:** `../specs/01-fundacao-e-acesso.md` (visão geral: `../SPEC.md`)

**What to build:** O operador entra com e-mail e senha, chega ao Dashboard (ainda vazio) ou à página que pediu, continua logado por 30 dias sem uso e, ao sair, a sessão deixa de existir no servidor. Usuários são criados só por SQL.

**Seams:**

- Testes HTTP de feature sobre a aplicação completa, com PostgreSQL real isolado por teste

**Blocked by:** `01-limpar-esqueleto`

Status: ready-for-agent

- [ ] Login válido volta à página pedida; sem página pedida, vai ao Dashboard
- [ ] E-mail inexistente e senha errada dão erros idênticos no mesmo campo
- [ ] A sexta tentativa em um minuto, para o mesmo e-mail e origem, é bloqueada mesmo com a senha certa, e a mensagem diz quanto esperar
- [ ] Hashes `$2y$` (v1) e `$2a$` (pgcrypto) permitem entrar
- [ ] A sessão fica no banco e dura 30 dias de inatividade, sem o cookie "lembrar de mim"; o `.env.example` reflete isso
- [ ] Cookie de sessão é `HttpOnly`, `SameSite=Lax` e `Secure` quando a URL é HTTPS
- [ ] Logout apaga a sessão atual no servidor e mantém outra sessão do mesmo usuário
- [ ] Visitante em página protegida vai ao login; usuário logado em `/login` vai ao Dashboard
- [ ] Operação que altera dados sem token CSRF é recusada, com teste que ative a proteção se o ambiente de teste a desligar
- [ ] Trocar o hash da senha no banco derruba as sessões daquele usuário
- [ ] Não existe rota de cadastro, e nenhum dado enviado às páginas contém senha ou hash
- [ ] O README documenta o SQL de criar usuário e de trocar senha, com dados fictícios
