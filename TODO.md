# TODO

## Pendente

- [ ] Revisar a responsividade: menu recolhível e telas no celular (critério manual do ticket 03).

## Antes de ir para produção

- [ ] Trocar as senhas dos dois usuários vindos do seeder da v1, que são fracas e iguais. A troca encerra as sessões do usuário:

  ```sql
  CREATE EXTENSION IF NOT EXISTS pgcrypto;

  UPDATE users
  SET password = crypt('nova-senha', gen_salt('bf', 12)), updated_at = now()
  WHERE email = 'fulano@example.com';
  ```

- [ ] Guardar o `APP_KEY` da v1 fora do projeto e tirar `APP_KEY_V1` do `.env` (ticket 17).
- [ ] Remover o comando de importação (ticket 18).
