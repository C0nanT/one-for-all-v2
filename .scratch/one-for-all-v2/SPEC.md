# Spec: One-for-All v2

Status: ready-for-agent

Spec única da reescrita. O detalhe está em quatro specs, que **fazem parte desta** e devem ser lidas junto:

- `specs/01-fundacao-e-acesso.md`: tickets 01 a 03
- `specs/02-contas-a-pagar.md`: tickets 04 a 10
- `specs/03-cartao-de-transporte.md`: tickets 11 a 14
- `specs/04-importacao-v1.md`: tickets 15 a 18

Quem implementa um ticket lê a spec indicada nele. Quem revisa o conjunto confere as quatro.

## Problem Statement

O One-for-All v1, em Laravel PHP e Vue, funciona, mas tem cadastro aberto, sessão que nunca expira, defeitos em pagamentos, notas e saldo de cartão, e duas aplicações para um só operador.

## Solution

Um monolito em Laravel for Rust, com telas Inertia e React, que mantém as regras da v1, corrige os defeitos conhecidos e recebe o histórico existente.

## User Stories

Ver a seção User Stories de cada spec detalhada.

## Implementation Decisions

- As decisões de cada módulo estão na spec dele. As regras transversais (dinheiro, datas, validação, erros, idioma) estão na spec 01 e valem para todas.
- A ordem é dada pelo campo "Blocked by" dos tickets. Depois do ticket 03, contas (04 a 10) e cartões (11 a 14) podem andar em paralelo.

## Testing Decisions

- Um bom teste confere só o comportamento visto de fora. Seams acordados:
  - testes HTTP de feature sobre a aplicação completa, com PostgreSQL real isolado por teste;
  - Tacom simulada pelo cliente HTTP falso do framework;
  - execução direta do comando de importação.
- Os testes usam banco, então são testes de estado compartilhado.

## Out of Scope

Ver a seção Out of Scope de cada spec detalhada.

## Further Notes

- Tickets 14 e 17 são gates humanos. O 17 grava os dados reais da v1.
