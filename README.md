# Role-Based Auth API — Laravel for Rust

The same API as the Spring Boot / Django / Axum / Laravel-PHP versions — JWT-style token auth,
roles, permissions, users CRUD, API docs — built with **[Laravel for Rust](https://laravel.com/rust)**
(`laravel-rust` 0.2, a full-stack framework on Axum + Tokio), the way the framework intends:
macro-driven models, validated inputs, policies and request guards - organised as **Controller → Service → Repository → Model**.

> **Verified:** `cargo check` (0 warnings), **21 integration tests** against real PostgreSQL, and a live run of the
> binary (`migrate` → `db:seed` → `serve` → login, paginated lists, validation/error bodies, self-delete guard,
> Swagger UI). **Toolchain caveat:** the framework declares Rust ≥ 1.99; I could only get 1.97 in my sandbox and
> built with `--ignore-rust-version`. It compiled and passed everything, and 1.99+ is a superset, but run
> `cargo test` once on your machine to confirm. Laravel for Rust is **0.x beta**: expect breaking changes.

## Quick start

```bash
cp .env.example .env              # set DATABASE_URL
createdb role_auth
cargo run -- migrate              # schema
cargo run -- db:seed              # permissions, ROLE_ADMIN, ROLE_USER, admin account
cargo run -- serve                # http://127.0.0.1:8000
cargo test                        # per-test isolated database copies; needs CREATEDB rights
```

* Swagger UI: `http://localhost:8000/api/docs` (set `DOCS_ENABLED=true`; **off by default**)
* Default admin: `admin@example.com` / `Admin@12345` (refused when `APP_ENV=production`; set `SEED_ADMIN_PASSWORD`)
* Housekeeping: `cargo run -- tokens:purge` (scheduled daily; run `schedule:work` or a cron entry for `schedule:run`)

## Architecture: Controller → Service → Repository → Model

```
Request ─► Controller ─► Service ─► Repository ─► Model ─► PostgreSQL
              │             │            │
        (HTTP only)   (business rules) (all queries)
              ▼
        Resource + ApiResponse + Message enum
```

| Layer | Path | Responsibility |
|---|---|---|
| Controller | `src/http/controllers/*_controller.rs` | Handles the request: extractors, policy authorisation, calls **one** service method, wraps the result in a Resource and an `ApiResponse`. No rules, no queries. |
| Input (form request) | `src/http/inputs/` | Validation + `authorize(Policy::ability)` (403 before any validation runs) |
| Service | `src/services/*_service.rs` | Business logic: lockout, token rotation/reuse detection, protected built-in roles, "can't delete yourself", transactions |
| Repository | `src/repositories/*_repository.rs` | The **only** place that builds queries / calls `create!`, `update!`, relation `attach`/`sync`. Returns models |
| Model | `src/models/` | `#[model]` structs (UUIDv7 keys) + tiny domain helpers (`can_authenticate`, `is_system`) |
| Resource | `src/http/resources/` | Exact JSON shape of each model; models are never serialised directly |
| Message enum | `src/enums/message.rs` | **Every** response/error message lives here as an enum variant - no string literals in controllers or services |
| Response envelope | `src/http/api_response.rs` | `ApiResponse` - the one shape for success *and* failure |
| Error mapping | `src/errors.rs` + `src/http/exception_handler.rs` | `ApiError` (status per variant, message from the enum) and one responder that puts *every* error (validation, 401/403/404/405/429/500) into the envelope |

Services and repositories are stateless unit structs with `async` associated functions
(`UserService::create(..)`, `UserRepository::find_with_access(..)`), so there is no wiring and no
dependency container to maintain. Policies call `AccessService::allows(..)`.

## Response format

Every response - success or failure - looks like this, and `status_code` always equals the HTTP status:

```json
{
  "status_code": 200,
  "message": "Users retrieved successfully.",
  "data": {
    "result": [ { "id": "…", "email": "…", "roles": ["ROLE_ADMIN"] } ],
    "pagination": { "current_page": 1, "per_page": 20, "total": 2, "last_page": 1,
                    "has_more_pages": false, "next_page_url": null, "prev_page_url": null }
  }
}
```

* `data.result` - the payload (an object, an array for lists, or `null` for deletes / logout / errors)
* `data.pagination` - only on lists (`?page=1&size=20`, size clamped to 100)
* `data.errors` - only on `422`, `{ "field": ["message", …] }`

Adding a message = add a variant to `Message` and its text in `Message::text()`; nothing else changes.

## Security design

| Concern | Implementation |
|---|---|
| Passwords | Framework `PasswordHash` (**bcrypt**, `BCRYPT_ROUNDS`, default 12, ≤72 bytes — the framework has no Argon2id option); policy `8+ chars, mixed case, numbers`; hashes never serialised |
| Access tokens | 64-char CSPRNG opaque tokens, **only the SHA-256 is stored**, 15-minute expiry, resolved by the `ApiTokens` request guard |
| Refresh tokens | Single-use rotation; the old token is spent by a conditional `UPDATE` (a race has exactly one winner); **replaying a spent token revokes the whole family** and all access tokens |
| Authorization | `#[validate(authorize(Policy::ability))]` runs **before** validation (403 before any field/uniqueness probing); permissions read from the DB on every request, so role changes/disabling apply immediately |
| Account state | Disabled/locked accounts can't authenticate; disabling, locking, password change and refresh-reuse end all sessions |
| Brute force | Per-account lockout (5 failures → 15 min; atomic counter) + per-IP `Throttle` (10/min on credential endpoints, 120/min elsewhere); during a lockout even the correct password gets the generic 401 |
| Enumeration | Identical 401 for wrong email/password; a hash is computed for unknown emails to even out timing; UUIDv7 ids |
| Least privilege | `ROLE_USER` has **no** management permissions; built-in roles/permissions can't be renamed/deleted; admins can't delete/disable themselves |
| Hardening | `nosniff`, `X-Frame-Options: DENY`, `no-referrer`, `no-store`, CSP `default-src 'none'` (docs page gets a narrowly widened CSP), docs disabled by default |
| ACID | multi-step writes run in `db::transaction`; DB `UNIQUE` / `FOREIGN KEY` constraints are the final guard |

## Endpoints (all under `/api/v1`)

| Method | Path | Requires |
|---|---|---|
| POST | `/auth/register` `/auth/login` `/auth/refresh-token` `/auth/logout` | public (throttled) |
| GET / POST | `/auth/me` / `/auth/change-password` | access token |
| GET, POST | `/users` | `users:read` / `users:create` |
| GET, PUT, DELETE | `/users/{user}` | `users:read` / `update` / `delete` |
| PATCH | `/users/{user}/roles` | `users:update` |
| GET, POST · GET, PUT, DELETE · PATCH `/{role}/permissions` | `/roles…` | `roles:*` |
| GET, POST · GET, PUT, DELETE | `/permissions…` | `permissions:*` |
| GET | `/up` (root) | health check |

## Differences from the other backends

* The response envelope is `{status_code, message, data.result}` (the Axum/Laravel-PHP versions use `{success, message, data}`).
* bcrypt instead of Argon2id (framework limitation).
* The OpenAPI spec is written by hand; keep `docs/openapi.yaml` in sync when you add routes.
* Production checklist: `APP_ENV=production`, strong `SEED_ADMIN_PASSWORD`, `CACHE_STORE=redis`, HTTPS only,
  leave `DOCS_ENABLED` unset.




## Setup commands used on this machine

```bash
# 1. Rust: the system cargo was 1.75 (too old for edition 2024 / laravel-rust 0.2).
#    Install a recent stable toolchain with rustup and make it the active cargo/rustc.
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh -s -- \
  -y --profile minimal --default-toolchain stable --no-modify-path
export PATH="$HOME/.cargo/bin:$PATH"        # rustc/cargo 1.100.1 here
# This PATH export is already persisted in ~/.bashrc and ~/.profile, and the
# rustup proxies are symlinked into ~/.local/bin, so new shells work directly.
# In a shell that already ran `cargo`, clear the cached path once with `hash -r`.

# 2. PostgreSQL: create the database (use the local postgres role's password).
export PGPASSWORD='<local postgres password>'
createdb -U postgres -h 127.0.0.1 role_auth

# 3. .env: copy .env.example and set DATABASE_URL for the new database.
#    Special characters in the password must be URL-encoded in the URL
#    (e.g. % -> %25, * -> %2A, [ -> %5B, > -> %3E). Then verify:
set -a && . ./.env && set +a
psql "$DATABASE_URL" -tAc 'select current_database(), current_user'

# 4. Build check, schema and seed data.
cargo check --locked
cargo run --locked -- migrate               # 8 migrations
cargo run --locked -- db:seed               # 2 roles, 12 permissions, admin user

# 5. Run the API. Port 8000 was already taken by another app on this machine,
#    so the server was started on 8001 instead.
target/debug/role-auth-api serve --host 127.0.0.1 --port 8001

# 6. Smoke test from another shell.
curl -sS -o /dev/null -w '%{http_code}\n' http://127.0.0.1:8001/up
curl -sS -X POST http://127.0.0.1:8001/api/v1/auth/login \
  -H 'Content-Type: application/json' \
  -d '{"email":"admin@example.com","password":"Admin@12345"}'
curl -sS -o /dev/null -w '%{http_code}\n' http://127.0.0.1:8001/api/docs

# 7. Tests (20/20 pass). The docs test assumes DOCS_ENABLED is unset, while
#    this .env enables Swagger UI, so override it for the test run only.
DOCS_ENABLED=false cargo test --locked
```

> The database password is **not** written here: read it from your local setup and keep it
> URL-encoded in `.env` (the file is gitignored). The server stays running in the background
> on port 8001; start it again with the `serve` command above after a reboot.
cd /var/www/role-auth-laravel-rust
hash -r
cargo run --locked -- serve --host 127.0.0.1 --port 8001
http://127.0.0.1:8001/up

## Build and deploy

```bash
# 1. Toolchain + tests (the docs test expects DOCS_ENABLED unset)
export PATH="$HOME/.cargo/bin:$PATH"
cd /var/www/role-auth-laravel-rust
DOCS_ENABLED=false cargo test --locked

# 2. Build the optimized binary
cargo build --release --locked
ls -lh target/release/role-auth-api

#    Or produce a source-free tarball (binary + .env + .env.example + storage/logs):
./scripts/package.sh
#    -> deploy/role-auth-api-<version>-<timestamp>.tar.gz
#    Copy that tarball to the server and unpack it there; no Rust or source is needed.
#    The binary must match the server's OS/CPU (here: linux x86_64, glibc).

# 3. Deploy artifacts. Migrations, seeders and the OpenAPI spec are compiled into
#    the binary, so only the binary, .env and a writable storage/logs are needed.
#    (This machine has no sudo; run these steps on a host where you have root.)
sudo install -d -m 0755 /opt/role-auth-api /opt/role-auth-api/storage/logs
sudo install -m 0755 target/release/role-auth-api /opt/role-auth-api/role-auth-api
sudo install -m 0600 .env /opt/role-auth-api/.env

# 4. Prepare the target database (first deploy only)
cd /opt/role-auth-api
./role-auth-api migrate
# APP_ENV=production refuses the default admin password: set SEED_ADMIN_PASSWORD in .env
./role-auth-api db:seed

# 5. Run as a service (port 8000 is often taken by another app on this box)
sudo tee /etc/systemd/system/role-auth-api.service >/dev/null <<'UNIT'
[Unit]
Description=Role-Based Auth API (Laravel for Rust)
After=network.target

[Service]
Type=simple
User=www-data
Group=www-data
WorkingDirectory=/opt/role-auth-api
EnvironmentFile=/opt/role-auth-api/.env
ExecStart=/opt/role-auth-api/role-auth-api serve --host 127.0.0.1 --port 8001
Restart=on-failure

[Install]
WantedBy=multi-user.target
UNIT
sudo systemctl daemon-reload
sudo systemctl enable --now role-auth-api
sudo systemctl status role-auth-api --no-pager

# 6. Verify through the reverse proxy / local port
curl -sS -o /dev/null -w '%{http_code}\n' http://127.0.0.1:8001/up
```

> Production: set `APP_ENV=production`, a strong `SEED_ADMIN_PASSWORD`, leave `DOCS_ENABLED` unset,
> use HTTPS only (terminate TLS in nginx/Caddy in front of `127.0.0.1:8001`), and keep `.env` readable
> only by the service user. Without systemd, run `./role-auth-api serve --host 127.0.0.1 --port 8001`
> directly from `/opt/role-auth-api`.