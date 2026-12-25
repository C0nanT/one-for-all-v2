# Spec 02: Contas a pagar e Dashboard

Ordem: depende da spec 01.

## Problem Statement

O operador acerta todo mês as despesas da casa: quanto foi cada conta, quem pagou e o que ficou em aberto. Na v1 isso funciona, mas um pagamento registrado por engano não pode ser excluído, contas não podem ser renomeadas ou removidas pela tela, deixar o valor em branco registra "sem cobrança" sem querer, e períodos inválidos causam erro interno ou gravam no mês errado.

## Solution

Uma tela mensal com as contas recorrentes, o status de cada uma, o total, a divisão por pessoa e as notas avulsas. O operador registra, corrige e exclui pagamentos, e gerencia contas e notas no mesmo lugar. O Dashboard resume o mês que fechou em um gráfico. As regras da v1 são mantidas e os defeitos conhecidos, corrigidos.

## User Stories

### Mês

1. Como operador, quero que a tela abra no mês anterior, para acertar o mês que acabou de fechar.
2. Como operador, quero avançar e voltar de mês, para consultar outros períodos.
3. Como operador, quero que contas, resumo e notas mudem juntos ao trocar de mês, para nunca ver dados misturados.
4. Como operador, quero que o mês fique no endereço da página, para recarregar ou salvar o link sem perder o lugar.
5. Como operador, quero que a navegação pare em setembro de 2025, para não passar por meses sem uso.
6. Como operador, quero ver o nome do mês em português, para reconhecê-lo rápido.

### Contas

7. Como operador, quero criar uma conta só com o nome, para acompanhar uma despesa nova.
8. Como operador, quero que a conta apareça sozinha em todos os meses, para não recriá-la.
9. Como operador, quero renomear uma conta, para corrigir ou atualizar o nome.
10. Como operador, quero excluir uma conta que não uso mais, para limpar a lista.
11. Como operador, quero confirmar antes de excluir uma conta, para não removê-la sem querer.
12. Como operador, quero que pagamentos de conta excluída continuem no total, para o histórico não mudar.
13. Como operador, quero ver primeiro as contas não pagas, em ordem alfabética, para saber o que falta.
14. Como operador, quero ver status, valor, pagador e período de cada conta, para conferir de uma vez.

### Pagamentos

15. Como operador, quero registrar valor, pagador e mês de um pagamento, para dar baixa na conta.
16. Como operador, quero que o mês venha preenchido com o que está na tela, para digitar menos.
17. Como operador, quero digitar só números e ver o valor em reais, para não me preocupar com vírgula.
18. Como operador, quero registrar que não houve cobrança no mês, para diferenciar de "ainda não paguei".
19. Como operador, quero que valor em branco seja recusado, para não registrar "sem cobrança" por engano.
20. Como operador, quero que o pagador seja obrigatório quando há valor, para a divisão ficar correta.
21. Como operador, quero escolher qualquer pessoa como pagador, para registrar o que outra pessoa pagou.
22. Como operador, quero ser avisado se a conta já tem pagamento naquele mês, para não duplicar.
23. Como operador, quero editar valor, pagador e mês, para corrigir um erro.
24. Como operador, quero excluir um pagamento com confirmação, para a conta voltar a não paga.
25. Como operador, quero registrar o pagamento de novo depois de excluí-lo, para refazer o lançamento.

### Resumo

26. Como operador, quero ver o total do mês, para saber quanto a casa gastou.
27. Como operador, quero ver quanto cada pessoa pagou e a proporção, para acertar as contas entre nós.
28. Como operador, quero que a soma seja exata nos centavos, para confiar no número.

### Notas

29. Como operador, quero anotar um gasto avulso com texto, conta, valor, data e autor, para lembrar dele depois.
30. Como operador, quero escolher o autor da nota, para registrar em nome de outra pessoa.
31. Como operador, quero ver as notas do mês, da mais recente para a mais antiga, para revisar os gastos.
32. Como operador, quero editar e excluir notas, para mantê-las corretas.
33. Como operador, quero que notas não alterem o total do mês, para não contar o gasto duas vezes.
34. Como operador, quero continuar vendo notas de contas excluídas, para não perder histórico.
35. Como operador, quero ser impedido de criar nota em conta excluída, para não gerar registro sem sentido.

### Dashboard

36. Como operador, quero ver quantas contas do mês anterior estão pagas, não pagas e sem cobrança, para saber a situação ao entrar.
37. Como operador, quero clicar no resumo e ir para Contas a pagar, para resolver o que falta.
38. Como operador, quero uma mensagem clara quando não há contas, para não ver um gráfico vazio.

## Implementation Decisions

### Dados

- **Contas:** nome até 80 caracteres, pode repetir, com exclusão lógica (`deleted_at`).
- **Pagamentos:** conta, valor `decimal(15,2)`, pagador opcional, período como data sempre no dia 01. Restrição única de conta e período no banco.
- **Pagamentos não têm exclusão lógica**, ao contrário da v1. Com ela, a linha excluída continuaria ocupando o par conta e período e impediria registrar de novo. Excluir pagamento é definitivo.
- **Notas:** conta, usuário autor, texto até 1000, valor `decimal(15,2)` obrigatório, data real, com exclusão lógica.
- Pagador e autor impedem apagar o usuário no banco.
- O framework não filtra registros com exclusão lógica automaticamente, nem na busca do registro pela rota. O filtro é explícito: conta ou nota excluída responde 404 em qualquer operação.
- Seeder das 13 contas da v1, que cria apenas as que não existirem pelo nome: Aluguel, Celesc, Internet Casa, Unimed, Uniodonto Conan, Cartão Conan, Cartão Emilly, Transporte Conan, Transporte Emilly, Internet Cell Conan, Internet Cell Emilly, Comida / Flash, Outros gastos Emilly. Não rodar se a importação da spec 04 for usada.

### Período

- Uma única leitura de período, usada por contas, pagamentos, notas e Dashboard. Aceita `YYYY-MM`, `YYYY-MM-DD` e `DD-MM-YYYY`, e normaliza para o dia 01. `01-02-2026` é fevereiro. As telas usam só `YYYY-MM`.
- Página sem período abre o mês anterior em `America/Sao_Paulo`, nunca antes de 09/2025. O mesmo cálculo serve ao Dashboard.
- Página com período inválido responde 422. A leitura padrão de parâmetros do framework responde 400, então a conversão precisa ser tratada.
- Pagamento com período ausente, vazio ou inválido dá erro de validação e não grava nada.
- O limite de 09/2025 é regra de tela, como na v1. O servidor não recusa meses anteriores, para não esconder dados importados.

### Status, ordem e totais

- Status é calculado, nunca gravado: `unpaid` sem pagamento, `paid` com valor maior que zero, `paid_zero` com valor zero. Textos: Unpaid, Paid, No charge.
- Ordem: sem pagamento primeiro, depois com pagamento (pagas e sem cobrança juntas). Em cada grupo, por nome e depois por id.
- Total do mês soma todos os pagamentos, inclusive de contas excluídas.
- Total por pessoa: do maior para o menor, sem os pagamentos sem pagador. A porcentagem é sobre a soma dos pagamentos com pagador.
- Contagem: `paid` e `paid_zero` contam contas com pagamento, inclusive excluídas. `unpaid` é o número de contas ativas menos os dois, com mínimo zero. A distorção com contas excluídas é conhecida e **mantida por decisão**.
- Notas nunca entram em totais ou contagens.

### Operações

- Página de contas: recebe o período e entrega contas do mês com status e pagamento, resumo, notas do mês, usuários e o mês mínimo.
- Conta: criar, renomear, excluir. Não há página de conta individual, o que elimina o status errado que a v1 devolvia ao ver ou renomear.
- Pagamento, como sub-recurso da conta: criar, editar, excluir. Pagamento de outra conta responde 404.
- Nota: criar, editar, excluir.
- Toda operação volta para a tela no mesmo mês, com aviso de sucesso.

### Validação

- Valor: obrigatório, número, de zero até 999.999.999.999,99, no máximo duas casas decimais. O teto acompanha os 14 dígitos do campo da tela.
- Pagador: obrigatório se o valor for diferente de zero; opcional se for zero. Se enviado, precisa existir. Valor zero com pagador é aceito e o pagador é gravado.
- Editar pagamento recebe todos os campos. Mudar para mês ocupado pela mesma conta dá erro no período; manter o próprio mês não é conflito.
- Duplicidade é garantida pela restrição do banco. A violação vira erro de validação no período, inclusive com dois pedidos simultâneos. Mensagem: `The period has already been taken.`
- Nota: todos os campos obrigatórios ao criar. Ao editar, campo ausente mantém o valor atual.
- Nota não aceita conta excluída ao criar nem ao trocar de conta. Editar outros campos de uma nota cuja conta já foi excluída continua permitido, mesmo que o formulário reenvie a conta atual.

### Tela de contas

- Botões de mês anterior e próximo. O anterior fica desabilitado em 09/2025. Sem limite para o futuro.
- Tabela: conta, status, valor, pagador, período, ações. Não paga oferece Pagar; as demais, Editar e excluir pagamento. Toda conta oferece renomear e excluir.
- Campo de dinheiro: só números, os dois últimos são centavos. `150050` vira `R$ 1.500,50`. Até 14 dígitos.
- **Campo vazio é diferente de zero.** Vazio bloqueia o envio. Digitar zero registra "sem cobrança", desabilita o pagador e o envia nulo.
- Pagar: mês inicial é o da tela, pagador inicial é o primeiro da lista. Anos de 2025 até o maior entre o ano atual e o ano da tela, para o mês exibido sempre poder ser escolhido. Em 2025, só de setembro em diante.
- Notas: data inicia em hoje. Excluir nota não pede confirmação, como na v1. Nota salva com data de outro mês não aparece na lista atual.
- Nota de conta excluída mostra "Deleted account" no lugar do nome.

### Dashboard

- Gráfico de rosca com pagas, não pagas e sem cobrança, e a soma das três no centro. Mês anterior, sem seletor. Clicar leva a Contas a pagar.
- Estado vazio quando a soma é zero.
- As fatias têm legenda com nome e número, para não depender só da cor.

## Testing Decisions

- Um bom teste envia o pedido que a tela enviaria e confere resposta, dados da página e banco. Cálculos são conferidos pelo que a página recebe, não chamando a função de cálculo.
- **Seam acordado:** testes HTTP de feature sobre a aplicação completa, com PostgreSQL real isolado por teste. O mesmo da spec 01.
- O relógio é controlado pelo recurso de tempo do framework.
- Precedente: testes HTTP da spec 01 e factories junto dos modelos.
- Casos obrigatórios:
  - **Período:** três formatos levam a fevereiro; ausente abre o mês anterior; virada de mês entre 21h e meia-noite de Brasília; janeiro volta para dezembro; inválido dá 422 na página e erro de campo no pagamento.
  - **Pagamento:** dia 15 vira dia 01; duplicado é recusado; a restrição do banco vira erro de validação e não 500; positivo sem pagador é recusado; zero sem pagador vira `paid_zero`; vazio, negativo, três casas decimais, acima do teto e pagador inexistente são recusados.
  - **Edição:** mesmo mês funciona, mês ocupado é recusado, pagamento de outra conta dá 404.
  - **Exclusão de pagamento:** a conta volta a `unpaid` e aceita novo pagamento no mesmo mês.
  - **Listagem:** ordem, total e soma por pessoa exatos, sem misturar meses.
  - **Conta excluída:** some da lista, valor continua no total e em `paid`; renomear, pagar ou excluir de novo dá 404.
  - **Contagem:** sem excluídas, a soma dos três é igual ao número de contas; `unpaid` nunca é negativo.
  - **Notas:** só o mês pedido, mais recente primeiro; edição parcial altera só o campo enviado; total não muda; conta excluída é recusada ao criar e tolerada ao editar outro campo.
  - **Acesso:** todas as operações exigem login.
- Conferência manual: campo de dinheiro, valor vazio contra zero, diálogos, gráfico nos dois temas.

## Out of Scope

- Vencimento, lembrete, recorrência com valor fixo, anexos e parcelamento.
- Corrigir a contagem distorcida por contas excluídas (decidido manter).
- Restaurar conta ou nota excluída pela tela.
- Relatórios de vários meses, busca, paginação e exportação.
- Usar o usuário logado como autor da nota (decidido manter a escolha).

## Further Notes

- Origem: mapeamento funcional da v1, seções 4, 7, 9.3, 9.4 e 11 (itens 5, 6, 7, 8, 15, 16 e 19).
- Decisões tomadas nesta spec, fora do mapeamento: exclusão definitiva de pagamento, teto de valor, anos do formulário acompanhando a tela, texto "Deleted account" e tolerância ao editar nota de conta excluída.
