# Spec 04: Importação dos dados da v1

Ordem: última. Depende do modelo de dados das specs 01, 02 e 03.

## Problem Statement

O operador tem meses de contas, pagamentos, notas e cartões na v1 e não quer perder nem redigitar nada. A cópia direta das tabelas não basta: os modelos diferem, as senhas da Tacom estão presas à chave antiga e os contadores de id precisam ser ajustados.

## Solution

Um comando de uso único que lê o banco da v1 e preenche o banco vazio da v2. Ele confere tudo antes de gravar, grava tudo ou nada e mostra um resumo para comparação. A v1 não é alterada.

## User Stories

1. Como operador, quero entrar na v2 com a mesma senha da v1, para não recriar usuários.
2. Como operador, quero ver os mesmos pagamentos e totais de cada mês, para confiar na nova versão.
3. Como operador, quero manter pagamentos e notas de contas excluídas, para os totais antigos não mudarem.
4. Como operador, quero manter quem pagou e quem escreveu cada nota, para preservar o histórico.
5. Como operador, quero que os cartões funcionem sem redigitar a senha da Tacom, para usar logo depois da troca.
6. Como operador, quero que o cartão "Default" com senha em formato antigo seja corrigido, para o login na Tacom funcionar.
7. Como operador, quero ser avisado de qual cartão tem senha ilegível, para saber o que resolver.
8. Como operador, quero simular a importação antes de gravar, para descobrir problemas sem risco.
9. Como operador, quero que um erro no meio não deixe dados pela metade, para poder tentar de novo.
10. Como operador, quero que o comando se recuse a gravar em banco já usado, para não misturar ou duplicar dados.
11. Como operador, quero que a v1 fique intacta, para poder voltar atrás.
12. Como operador, quero um resumo com contagens e totais por mês, para comparar com a v1.
13. Como operador, quero criar registros normalmente depois da importação, para não ter erro de id repetido.
14. Como operador, quero que nenhuma senha apareça na saída ou no log, para não expô-la.

## Implementation Decisions

### Forma

- Comando de console da aplicação, com opção de simulação que executa todas as leituras e conferências sem gravar.
- Lê a v1 por uma segunda conexão PostgreSQL, somente leitura, configurada por `V1_DATABASE_URL`. A chave antiga vem de `APP_KEY_V1`. As duas existem só durante a importação.
- **Não** colocar a chave antiga na lista de chaves anteriores do framework: ela passaria a valer também para cookies e sessões.
- O destino precisa estar com as tabelas de usuários, contas, pagamentos, notas, cartões e saldos vazias. Caso contrário, o comando para sem gravar.
- Tudo em uma única transação no destino. Qualquer falha desfaz tudo e devolve código de erro.

### O que é levado

| Dado | Regra |
|---|---|
| Usuários | Mesmo id, nome, e-mail e hash da senha, sem gerar novo hash |
| Contas | Mesmo id, com exclusão lógica |
| Pagamentos | Mesmo id. Período já é dia 01; se não for, parar e informar o id |
| Notas | Mesmo id, com exclusão lógica |
| Cartões | Mesmo id, com a senha recriptografada |

- Datas de criação e alteração são preservadas.
- Pagamentos da v1 com exclusão lógica não têm equivalente na v2. A v1 nunca os cria. Se houver algum, é ignorado e informado no resumo.
- Não levar: tokens, saldos, cache, filas, sessões e pedidos de troca de senha. Os saldos são refeitos na próxima consulta.
- Número ou CPF com caracteres que não são dígitos: importar como está e avisar com o id do cartão. A validação da spec 03 vai exigir a correção na próxima edição.
- Ao final, ajustar as sequências de id de todas as tabelas importadas, inclusive as que ficarem vazias.

### Senha da Tacom

- A chave da v1 tem o prefixo `base64:` e 32 bytes depois de decodificada.
- O valor é base64 de um JSON com `iv`, `value`, `mac` e `tag`. Conferir o `mac` (HMAC-SHA256 sobre `iv` e `value` ainda em base64) antes de decifrar com AES-256-CBC.
- O formato do framework Rust parece ser o mesmo, com os mesmos campos e o mesmo algoritmo padrão. Usar o decifrador dele com a chave antiga, se um teste com valor gerado pelo Laravel PHP confirmar. Senão, implementar os passos acima.
- Depois de decifrar, detectar o formato serializado do PHP, `s:<tamanho>:"<conteúdo>";`, e extrair o conteúdo. Só extrair se o tamanho em **bytes** bater com o conteúdo; caso contrário, tratar como senha comum.
- Gravar com a chave da v2, no formato que a spec 03 lê.
- Senha ilegível interrompe a importação e lista os ids de todos os cartões com problema, sem valores.

### Resumo

- Contagem por tabela na origem e no destino, itens ignorados e total de pagamentos por mês nos dois bancos.
- Divergência entre origem e destino desfaz a transação.
- Nunca mostra senha, hash, CPF ou número de cartão.

### Roteiro da troca

1. Subir o PostgreSQL da v1 e gerar um backup novo. **Conferir que o arquivo não tem 0 byte:** já há dois assim na pasta de backups.
2. Guardar o `APP_KEY` da v1 em local seguro.
3. Restaurar o backup em um banco separado do servidor usado pela v2 e apontar a importação para ele. Isso evita o conflito da porta 5432 e protege o banco original.
4. Criar o banco da v2 e rodar as migrations, sem seeders.
5. Simular, corrigir o que aparecer, importar.
6. Entrar, comparar alguns meses com a v1 e consultar o saldo de cada cartão.
7. Trocar as senhas dos dois usuários que vieram do seeder da v1, que são fracas e iguais.
8. Remover `V1_DATABASE_URL` e `APP_KEY_V1` do ambiente e apagar o banco restaurado.

## Testing Decisions

- Um bom teste roda o comando contra uma origem conhecida e confere o banco de destino, o código de saída e a saída. Não testa cada etapa isolada.
- **Seam acordado:** execução direta do comando, com PostgreSQL real. O resultado também é conferido por HTTP onde fizer sentido, como o login.
- A origem de teste é uma versão mínima do esquema da v1, com dados fictícios e uma chave criada para o teste. Pelo menos um valor cifrado deve ter sido gerado pelo Laravel PHP, para provar a compatibilidade.
- **A verificar antes de escrever os testes:** como o isolamento por transação do framework se comporta com duas conexões. Se não cobrir a segunda, usar um banco de origem próprio do teste, com limpeza explícita.
- Casos obrigatórios:
  - ids, valores, períodos, exclusões lógicas e datas iguais aos da origem;
  - usuário importado entra com a senha antiga;
  - totais de um mês com conta excluída iguais aos da origem;
  - senha da Tacom chega correta à Tacom falsa;
  - senha no formato serializado do PHP é extraída, inclusive com acento; senha comum parecida com esse formato não é alterada;
  - chave errada interrompe, não grava nada e lista os cartões;
  - destino não vazio é recusado;
  - simulação não grava nada;
  - criar um registro depois da importação funciona em todas as tabelas importadas;
  - a saída não contém senha, CPF nem número de cartão.

## Out of Scope

- Sincronização contínua ou uso das duas versões em paralelo.
- Importar saldos antigos, tokens e sessões.
- Importar parcialmente, pulando cartões com erro.
- Desligar a v1 ou apagar seus dados.
- Limpar os dados pessoais que estão no histórico do repositório da v1.

## Further Notes

- Não foi verificado se o cartão "Default" existe no banco real nem se a senha dele ainda está no formato antigo. A simulação mostrará.
- Em 25/12/2026 a v1 foi copiada para o banco `one_for_all_v1` do PostgreSQL compartilhado, a partir de um backup conferido (225 pagamentos, o último de 06/12). Isso já cumpre os passos 1 e 3 do roteiro. Repetir só se houver lançamentos na v1 depois dessa data.
- Os testes da v1 têm CPF e número de cartão reais, em trechos comentados e versionados. Se aquele repositório for público ou vier a ser, limpar também o histórico.
- Depois da troca concluída, o comando e a segunda conexão podem ser removidos do código.
- Origem: mapeamento funcional da v1, seções 3.3, 3.4, 12 e 13.
