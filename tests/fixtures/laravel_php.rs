//! Passwords encrypted by Laravel PHP, not by this application's own framework, with a key and
//! passwords made up for the tests. Generated on PHP 8.3.6 with `illuminate/encryption` v13.49.0,
//! installed by Composer in an empty folder, running:
//!
//! ```php
//! require 'vendor/autoload.php';
//!
//! $key = Illuminate\Encryption\Encrypter::generateKey('AES-256-CBC');
//! $encrypter = new Illuminate\Encryption\Encrypter($key, 'AES-256-CBC');
//!
//! echo 'base64:'.base64_encode($key), "\n";                  // KEY
//! echo $encrypter->encryptString('senha-ficticia-v1'), "\n"; // PLAIN, as v1's `encrypted` cast stores it
//! echo $encrypter->encrypt('sênha-fictícia'), "\n";          // SERIALIZED, as a v1 migration stored it
//! echo $encrypter->encryptString('s:5:"abc";'), "\n";        // LOOKALIKE, whose length is wrong
//! ```

pub const KEY: &str = "base64:+2Mm6yGGpq82aGgC2r8Dnypkas0JyRqU9QxAmMr/Se0=";

pub const PLAIN: &str = "eyJpdiI6IlNSYjVzS052UDdRcXdnNmlRclhEbXc9PSIsInZhbHVlIjoid3o3ZHNlcE1SNy95LzNkOG9uc092THpmN01wTm5talpVSUJIZVNVdVN4dz0iLCJtYWMiOiIzZjg5NDU4NWFiOWVlOGM1NzI3YmY4YTM2OGM5YzczNzFlOWQ1ZDAwZGI4NmEyOWUwM2IwMzAyMzljYzI1NDYwIiwidGFnIjoiIn0=";

pub const SERIALIZED: &str = "eyJpdiI6ImN2RmdDNm9xRGtnYU0wQko5MnNDNGc9PSIsInZhbHVlIjoiZVQ4dHJ5czkxWnhvNGgxdElYSmdkbWZmOEJyWkZvOG9Mamp0ZEEyMzU0ST0iLCJtYWMiOiJjNjg1Yjc0YWNmYTM3MjAwYTA4YWEyMjVmMGQ2YzVlYTc1ZDYzNzBhMzU2MjJhNmNiODA1YjIxZGQ1NTVmNmUwIiwidGFnIjoiIn0=";

pub const LOOKALIKE: &str = "eyJpdiI6IjRvazVOdEdkR0hWUHNad28ySWdvUmc9PSIsInZhbHVlIjoiM1d5Yy9mZHNhMk9BOTBRSXJpak51QT09IiwibWFjIjoiYTIwNWQwYWExODg3ZDRkZTVhMWNlZjIyZjYzZTVmZGZjNjJmM2UxZTE2NmFjMjY2NzA0MzQ4N2Y0NDI5YzkyYyIsInRhZyI6IiJ9";
