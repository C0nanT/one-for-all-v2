# TODO

## Pending

- [ ] Review responsiveness: collapsible menu and screens on phones (manual criterion of ticket 03).

## Before going to production

- [ ] Change the passwords of the two users that came from the v1 seeder, which are weak and identical. Changing one ends that user's sessions:

  ```sql
  CREATE EXTENSION IF NOT EXISTS pgcrypto;

  UPDATE users
  SET password = crypt('new-password', gen_salt('bf', 12)), updated_at = now()
  WHERE email = 'user@example.com';
  ```

- [ ] Store the v1 `APP_KEY` outside the project and remove `APP_KEY_V1` from `.env` (ticket 17).
- [ ] Remove the import command (ticket 18).
