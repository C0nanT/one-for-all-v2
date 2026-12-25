# Spec 03: Cartão de transporte (Tacom)

Ordem: depende da spec 01. Independe da spec 02.

## Problem Statement

O operador quer saber o saldo dos cartões de transporte da casa sem entrar no site da Tacom com cada conta. A v1 faz isso, mas mostra horário antigo depois de atualizar, devolve o saldo do cartão anterior quando o número é trocado, vira o dia às 21h, responde erro interno quando a rede falha e guarda dados pessoais que não usa, inclusive de cartões já excluídos.

## Solution

Uma tela com um bloco por cartão, mostrando saldo, titular e horário da consulta. O saldo do dia é reaproveitado e o operador pode forçar a atualização. Cada cartão guarda as próprias credenciais, com a senha criptografada e nunca exibida. O erro de um cartão não atrapalha os outros.

## User Stories

### Cartões

1. Como operador, quero cadastrar um cartão com nome, credenciais, número e CPF, para consultar o saldo dele.
2. Como operador, quero adicionar uma descrição opcional, para diferenciar cartões parecidos.
3. Como operador, quero ver todos os cartões em ordem de nome, para achar o que procuro.
4. Como operador, quero um convite para cadastrar quando não houver cartões, para saber por onde começar.
5. Como operador, quero editar um cartão, para corrigir dados.
6. Como operador, quero deixar a senha em branco ao editar e manter a atual, para não precisar redigitá-la.
7. Como operador, quero trocar a senha quando ela mudar na Tacom, para a consulta voltar a funcionar.
8. Como operador, quero que zeros à esquerda do número e do CPF sejam preservados, para a consulta encontrar o cartão.
9. Como operador, quero ser avisado ao salvar número ou CPF com caracteres que não são dígitos, para não descobrir o erro só na consulta.
10. Como operador, quero confirmar antes de excluir um cartão, para não perdê-lo por engano.
11. Como operador, quero que excluir o cartão apague também os saldos guardados, para não deixar dados pessoais para trás.

### Saldo

12. Como operador, quero ver o saldo ao abrir a tela, para não clicar em cada cartão.
13. Como operador, quero que a tela apareça antes dos saldos chegarem, para não esperar pela Tacom.
14. Como operador, quero que cada saldo carregue sozinho, para um cartão lento não segurar os outros.
15. Como operador, quero que o saldo do dia seja reaproveitado, para a tela abrir rápido.
16. Como operador, quero saber quando o saldo veio do cache, para decidir se atualizo.
17. Como operador, quero forçar a atualização, para ver o saldo depois de uma recarga ou viagem.
18. Como operador, quero ver o horário real da última consulta, mesmo se o saldo não mudou, para saber que a atualização funcionou.
19. Como operador, quero ver o nome do titular, para confirmar de quem é o cartão.
20. Como operador, quero que o dia vire à meia-noite de Brasília, para o cache seguir o meu dia.
21. Como operador, quero que trocar número, CPF ou usuário descarte o saldo de hoje, para não ver o saldo do cartão antigo.

### Falhas e segurança

22. Como operador, quero uma mensagem clara no cartão que falhou e um jeito de tentar de novo, para não recarregar a tela toda.
23. Como operador, quero distinguir demora de recusa da Tacom, para saber se tento de novo ou reviso os dados.
24. Como operador, quero continuar vendo os outros cartões quando um falha, para não perder a tela inteira.
25. Como operador, quero que a senha nunca apareça na tela, em resposta ou em log, para protegê-la.
26. Como operador, quero que a senha fique ilegível no banco, para um backup vazado não expô-la.
27. Como mantenedor, quero que a falha registre etapa e status, para descobrir a causa sem expor dados pessoais.
28. Como mantenedor, quero apontar o sistema para outra URL da Tacom, para testar sem chamar a real.

## Implementation Decisions

### Dados

- **Cartões:** nome, descrição opcional, usuário Tacom, senha criptografada, número e CPF. Número e CPF são **texto**. Exclusão definitiva.
- **Saldos:** cartão, dia, saldo `decimal(10,2)`, número informado pela Tacom, último uso, titular e instante da consulta. Um por cartão por dia, com restrição única no banco.
- O vínculo do saldo com o cartão é obrigatório e apaga em cascata.
- **A resposta completa da Tacom não é guardada.** Só os campos acima, porque titular e último uso também precisam voltar do cache.
- O instante da consulta é uma coluna própria, gravada em toda consulta, mesmo com resposta idêntica.

### Credenciais

- Senha criptografada com o recurso do framework e a chave da aplicação do v2.
- A senha é decifrada **somente no momento de chamar a Tacom**, não ao carregar o cartão. A coluna criptografada automática do framework falha a consulta inteira se um valor for ilegível, o que derrubaria a lista por causa de um cartão. O modelo guarda o texto cifrado, fora da serialização.
- Assim, um cartão com senha ilegível aparece na lista, falha só no próprio saldo e pode ser consertado ao editar.
- Usuário, número e CPF são enviados à tela, que precisa deles para editar. A senha, nunca, nem cifrada.
- Sem dono: todo usuário logado vê e altera todos os cartões.

### Validação

- Criar: nome até 80, usuário até 255, senha até 255, número até 50 e CPF até 14 são obrigatórios. Descrição até 500 é opcional.
- Editar: campo ausente mantém o atual. Descrição aceita nulo. Senha vazia no formulário é omitida do envio; se chegar vazia ao servidor, é erro de validação.
- Número e CPF aceitam **somente dígitos**. Não conferir dígito verificador. Espaços nas pontas são aparados antes.
- Senha não é aparada.
- Credenciais não são testadas ao salvar. Cartões repetidos são aceitos.

### Consulta de saldo

- Sub-recurso do cartão com duas operações, únicas do sistema que respondem JSON: obter o saldo, que usa o de hoje se houver, e atualizar, que sempre chama a Tacom. O parâmetro `refresh=1` da v1 não é mantido.
- A página de cartões entrega só os cartões. Cada bloco busca o próprio saldo, em paralelo.
- Resposta: saldo como texto decimal, horário da consulta, se veio do cache, número do cartão, último uso e titular. Os dois últimos podem ser nulos. Último uso é entregue, mas não exibido.
- "Hoje" é a data em `America/Sao_Paulo`.
- Gravação em uma única instrução de inserir ou atualizar, para suportar consultas simultâneas.
- Mudar número, CPF ou usuário apaga o saldo de hoje na mesma transação da edição. Mudar só nome, descrição ou senha não apaga.
- Falha não grava nada e não devolve o saldo anterior como alternativa.

### Integração com a Tacom

- Cliente próprio, registrado como serviço, com URL base configurável por `TACOM_BASE_URL`. Padrão: `https://api.tacom.srv.br`.
- **Passo 1, login:** `POST {base}/authentication/v1/auth2/login`, JSON com `username` e `password`. Usa `access_token`, texto não vazio.
- **Passo 2, cartão:** `GET {base}/citsoa-recarga/v1/citsbe/recarga/solicitacaocarga/v2/findCartao/{card_number}/0/{cpf}`, com o token no cabeçalho `Authorization: Bearer`. O `0` é fixo e seu significado é desconhecido.
- Campos lidos: `saldo` (obrigatório, número ou texto numérico), `codExternoCartao` (na falta, usa o número cadastrado), `dataUsoCartao` e `dependenteTitular.dependente.nome` (na falta, nulos).
- `dataUsoCartao` é repassado como veio, sem conversão.
- O token da Tacom não é guardado. Cada consulta faz login novo.
- Limite de 15 segundos por chamada, sem nova tentativa automática.

### Erros

- 502: Tacom recusou, resposta sem token ou sem saldo, falha de rede ou DNS, senha ilegível.
- 504: tempo esgotado.
- 404: cartão inexistente. 401: sem sessão.
- O corpo traz uma mensagem genérica, sem o motivo interno: `Unable to fetch transport card balance. Please try again later.` No 504: `The transport card service took too long to respond. Please try again later.`
- Log com id do cartão, etapa (decifrar, login ou consulta) e status recebido. **Nunca** senha, token, CPF, número do cartão ou corpo da resposta.
- Número e CPF fazem parte do endereço do passo 2, então o cliente HTTP deve ocultar a URL em logs, rastros e mensagens de erro. O framework tem recurso próprio para isso.

### Tela

- Um bloco por cartão: nome, descrição, número, usuário, saldo, titular, última atualização e selo "Cached".
- Ações: atualizar, editar, excluir com confirmação. Atualizar fica desabilitado durante a consulta.
- Depois de editar número, CPF ou usuário, o bloco busca o saldo de novo.
- Horário exibido no fuso de Brasília.

## Testing Decisions

- Um bom teste confere o que o operador recebe, o que ficou no banco e quais chamadas a Tacom recebeu. Não testa o cliente Tacom isolado.
- **Seams acordados:**
  - testes HTTP de feature sobre a aplicação completa, com PostgreSQL real isolado por teste;
  - Tacom simulada pelo cliente HTTP falso do framework. A Tacom real nunca é chamada em teste.
- Precedente: testes HTTP da spec 01. Os testes de cartão da v1 estão comentados e **não** servem de base, porque contêm dados pessoais reais.
- Só dados fictícios em testes, factories e seeders.
- Casos obrigatórios:
  - **Senha:** nenhuma resposta a contém; o valor no banco não é legível; a Tacom falsa recebe o original, inclusive com espaços nas pontas; editar sem senha mantém a anterior.
  - **Cadastro:** zeros à esquerda preservados até a chamada; número ou CPF com pontuação recusados.
  - **Cache:** segunda consulta no dia não chama a Tacom; atualizar sempre chama; nunca há dois saldos do mesmo cartão no dia; às 22h de Brasília o cache do dia ainda vale; depois da meia-noite, não.
  - **Horário:** atualizar com resposta idêntica muda o instante da consulta.
  - **Edição:** trocar número, CPF ou usuário força nova consulta; trocar só o nome, não.
  - **Exclusão:** apaga o cartão e seus saldos.
  - **Falhas:** login recusado, sem token, sem `saldo`, saldo não numérico e falha de conexão dão 502; tempo esgotado dá 504; nenhuma grava saldo.
  - **Isolamento:** com um cartão de senha ilegível, a lista abre, os outros têm saldo, e editar a senha dele resolve.
  - **Resposta:** saldo em número e em texto; titular ausente vira nulo.
  - **Acesso:** consulta sem sessão dá 401 em JSON; página sem sessão vai ao login.
- Conferência manual: uma consulta com a Tacom real, pela tela; e inspeção do log após uma falha, para confirmar que não há CPF, número ou senha.

## Out of Scope

- Recarga, extrato de viagens e histórico de saldo na tela.
- Consulta agendada e alerta de saldo baixo.
- Testar credenciais ao salvar.
- Operadoras além da Tacom.
- Mostrar o último uso do cartão.
- As variáveis `TACOM_USERNAME`, `TACOM_PASSWORD`, `TACOM_CARD_NUMBER` e `TACOM_CPF` da v1.

## Further Notes

- O contrato da Tacom foi levantado do código da v1, não de documentação oficial. Pode mudar sem aviso.
- Origem: mapeamento funcional da v1, seções 3.2, 4, 8, 9.5 e 11 (itens 3, 10, 11, 12, 13, 14 e 18).
- Decisões tomadas nesta spec, fora do mapeamento: exigir só dígitos em número e CPF, limite de 15 segundos, separar 502 de 504, e ocultar a URL da consulta nos logs.
