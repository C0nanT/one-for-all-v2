# Spec 01: Fundação e acesso

Ordem: esta é a primeira. As specs 02, 03 e 04 dependem dela.

## Problem Statement

O One-for-All v1 é dividido em um backend Laravel PHP e um frontend Vue, embora tenha um só operador. O cadastro é aberto a qualquer pessoa, o botão sair não encerra a sessão no servidor, o token nunca expira e o login aceita tentativas ilimitadas. O projeto v2 hoje é só o esqueleto do Laravel for Rust, com página de boas-vindas e nenhuma função do sistema.

## Solution

Um monolito único em Laravel for Rust, com telas Inertia e React. O operador entra com e-mail e senha, continua logado por até 30 dias sem uso e, ao sair, a sessão é apagada no servidor. Não há cadastro: usuários são criados direto no banco. A base inclui layout, menu, tema, avisos e tratamento de erro, prontos para os módulos das specs 02 e 03.

## User Stories

### Entrar e sair

1. Como operador, quero entrar com e-mail e senha, para acessar o sistema.
2. Como operador, quero ver o erro no próprio formulário quando errar o login, para corrigir sem sair da tela.
3. Como operador, quero que e-mail inexistente e senha errada deem a mesma resposta, para que ninguém descubra quais e-mails existem.
4. Como operador, quero que tentativas seguidas de login sejam limitadas, para dificultar a descoberta da minha senha.
5. Como operador, quero ser avisado de quanto esperar ao atingir o limite, para saber quando tentar de novo.
6. Como operador, quero continuar logado ao recarregar a página ou reabrir o navegador, para não digitar a senha toda vez.
7. Como operador, quero que a sessão expire após 30 dias sem uso, para que um aparelho esquecido não fique logado para sempre.
8. Como operador, quero que sair apague a sessão no servidor, para que uma cópia do cookie deixe de funcionar.
9. Como operador, quero que sair em um aparelho mantenha os outros logados, para não precisar entrar de novo em todos.
10. Como operador, quero ser levado à página que pedi depois de entrar, para continuar de onde parei.
11. Como operador, quero ir ao Dashboard se abrir a tela de login já logado, para não ver um formulário inútil.
12. Como operador, quero voltar à tela de login quando minha sessão não valer mais, para entender que preciso entrar de novo.

### Usuários

13. Como operador, quero que não exista tela nem rota de cadastro, para que ninguém crie conta sozinho.
14. Como operador, quero criar usuários por SQL e conseguir entrar com eles, para controlar o acesso.
15. Como operador, quero trocar uma senha por SQL e derrubar as sessões antigas daquele usuário, para revogar o acesso.
16. Como operador, quero que pessoas que não usam o sistema também sejam usuários, para escolhê-las como pagador ou autor de nota.

### Navegação e aparência

17. Como operador, quero um menu com Dashboard, Contas a pagar, Cartão de transporte, tema e sair, para chegar a tudo de qualquer tela.
18. Como operador, quero usar o sistema no celular e no computador, para consultar de onde estiver.
19. Como operador, quero alternar entre tema claro e escuro e ter a escolha lembrada, para usar o que me agrada.
20. Como operador, quero que a primeira visita siga o tema do meu sistema, para não precisar configurar.
21. Como operador, quero avisos temporários de sucesso e erro, para saber o resultado de cada ação.
22. Como operador, quero que o botão fique desabilitado enquanto a ação está em andamento, para não enviar duas vezes.
23. Como operador, quero páginas de erro claras e sem detalhe técnico, para saber o que houve sem expor o sistema.

### Operação

24. Como mantenedor, quero uma verificação de saúde pública, para monitorar o sistema.
25. Como mantenedor, quero que o CI rode formatação, lint, testes, typecheck e build, para não quebrar o projeto sem perceber.
26. Como mantenedor, quero que o banco recém-criado não tenha usuário com senha conhecida, para não abrir uma porta de entrada.

## Implementation Decisions

### Arquitetura

- Um só processo serve telas e regras, com PostgreSQL. Sem API pública, CORS, JWT, Redis, SQS, fila ou tarefa agendada.
- As operações são páginas e formulários Inertia. JSON é exceção, usado só na consulta de saldo (spec 03).
- Organização por recurso, como mandam as convenções do projeto: handlers enxutos com verbos padrão e sub-recursos no lugar de verbos próprios.
- Remover do esqueleto o que não será usado: página de boas-vindas, rota de versão, canal e middleware de exemplo, comando de exemplo, e os drivers de Redis e SQS.
- Antes de usar qualquer API do framework, ler a documentação da versão instalada (0.5).

### Autenticação

- Usar a sessão nativa do framework, com driver de banco. **Substitui** a decisão "token opaco com hash" do mapeamento e dispensa a tabela de tokens da v1.
- Duração: 30 dias de inatividade, configurada no tempo de vida da sessão. **Não** usar o cookie "lembrar de mim": ele é compartilhado entre aparelhos e uma cópia continuaria valendo depois do logout de um só aparelho.
- O identificador da sessão fica em texto no banco, mas o cookie é criptografado com a chave da aplicação. Ler o banco não basta para forjar uma sessão.
- Cookie `HttpOnly`, `SameSite=Lax` e `Secure` quando a URL da aplicação for HTTPS.
- Proteção CSRF nativa em toda operação que altera dados.
- Login: e-mail obrigatório e válido, senha obrigatória. Sem `device_name`.
- Limite de 5 tentativas por minuto por combinação de e-mail e rede de origem, com o recurso nativo da tentativa de login.
- Logout encerra apenas o aparelho atual.
- O retorno após o login usa o destino guardado na sessão pelo framework, não um parâmetro `redirect` na URL. Isso elimina redirecionamento para fora.
- Visitante em página protegida vai para o login. Chamada que espera JSON recebe 401.
- Aviso de "sessão expirada": mostrar quando uma ação falhar por sessão ou token CSRF vencido. A simples abertura de página por visitante vai ao login sem aviso.

### Usuários

- A tabela de usuários do esqueleto já atende: nome, e-mail único, senha em bcrypt custo 12.
- Hashes `$2y$` (v1) e `$2a$` (pgcrypto) são aceitos pelo framework.
- Trocar a senha no banco já invalida as sessões daquele usuário, pois a sessão guarda uma impressão digital do hash. Não é preciso apagar sessões à mão.
- Lista de usuários para seleção: id, nome e e-mail, ordenada por nome, completa. Nunca expõe senha ou token de lembrança. É fornecida como dado às páginas que precisam, sem rota própria.
- O README do projeto documenta o SQL de criar usuário e de trocar senha, com senha fictícia.
- O seeder padrão deixa de criar o usuário de teste, que hoje nasce com senha conhecida.

### Regras transversais

- Entrada: textos aparados, exceto senha; texto vazio vira nulo. É o padrão do framework.
- Validação acumula todos os erros, por campo, com o mecanismo padrão do framework e do Inertia. Esse é o único formato de erro de formulário.
- Erro 404, 405 e 500 usam a página de erro comum. Modo debug só no ambiente local.
- Dinheiro: decimal exato no servidor, `decimal(15,2)` no banco, **texto decimal** (`"1500.50"`) nos dados enviados às telas. Nunca ponto flutuante em cálculo.
- Instantes gravados em UTC. "Hoje" e "mês atual" são calculados em `America/Sao_Paulo`, a partir do relógio do framework, para os testes controlarem o tempo.
- Interface em inglês, com nomes de mês em português. Moeda `R$ 1.234,56`. Mantém a v1.

### Telas

- Rotas: login em `/login`, Dashboard em `/`, contas em `/accounts-payable`, cartões em `/transport-card`.
- Esta spec entrega o Dashboard como página vazia autenticada. A spec 02 preenche o conteúdo.
- Layout autenticado com barra lateral, recolhível em tela pequena.
- Reaproveitar a paleta clara e escura da v1. Os componentes são refeitos em React, sem portar código Vue.
- Tema no `localStorage`, chave `theme`, aplicado antes da primeira pintura para não piscar.
- Avisos temporários usam o recurso de flash do Inertia.

## Testing Decisions

- Um bom teste faz um pedido real e confere o que se vê de fora: resposta, redirecionamento, página e dados Inertia, e estado do banco. Não testa função interna nem o próprio framework.
- **Seam acordado:** testes HTTP de feature sobre a aplicação completa, com PostgreSQL real isolado por teste. É o único ponto de teste desta spec.
- Telas ficam com typecheck, lint, build e conferência manual. Sem testes de navegador.
- Precedente: os dois testes HTTP do esqueleto. O da boas-vindas e o da versão saem junto com as rotas.
- Casos obrigatórios:
  - login válido entra e volta à página pedida; sem página pedida, vai ao Dashboard;
  - e-mail inexistente e senha errada dão erros idênticos no mesmo campo;
  - a sexta tentativa em um minuto é bloqueada, mesmo com a senha certa;
  - hash `$2y$` e hash `$2a$` permitem entrar;
  - visitante em cada página protegida vai ao login;
  - usuário logado em `/login` vai ao Dashboard;
  - logout encerra a sessão atual e mantém outra sessão do mesmo usuário;
  - não existe rota de cadastro;
  - operação que altera dados sem token CSRF é recusada (conferir na documentação se o ambiente de teste desliga essa proteção);
  - nenhum dado enviado às páginas contém senha ou hash;
  - verificação de saúde responde sem login.
- Conferência manual: sessão após fechar o navegador, tema na primeira visita, tema sem piscar, menu no celular.

## Out of Scope

- Cadastro, edição e exclusão de usuário pelo sistema, recuperação de senha e verificação de e-mail.
- Papéis, permissões e dono de registro.
- Lista de aparelhos conectados.
- Contas, notas e conteúdo do Dashboard (spec 02), cartões (spec 03), importação (spec 04).
- Implantação em produção e domínio público.

## Further Notes

- A pasta do v2 ainda não é um repositório git. Convém iniciar antes de implementar, para haver histórico e o CI existente poder rodar.
- O `.env` do v2 aponta para o PostgreSQL 18 compartilhado da máquina, banco `one_for_all`. O PostgreSQL da v1 usa a mesma porta 5432, então os dois não sobem juntos sem trocar uma porta.
- Origem: mapeamento funcional da v1, seções 2, 3, 5, 6, 9.1, 9.2, 10 e 11 (itens 1, 2, 3, 4, 9 e 17).
