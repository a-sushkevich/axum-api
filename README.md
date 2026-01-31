# axum-api

A REST API built with [Axum](https://github.com/tokio-rs/axum) (Rust). Includes a versioned users API, health check, OpenAPI/Swagger docs, and config from environment.

## Features

- **Axum 0.8** – HTTP server and routing
- **Health check** – `GET /health`
- **Users API (v1)** – CRUD at `/api/v1/users` (PostgreSQL via repository layer)
- **OpenAPI / Swagger UI** – Docs at `/swagger-ui`, spec at `/api-docs/openapi.json` ([utoipa](https://docs.rs/utoipa) + utoipa-swagger-ui)
- **Config from env** – `HOST`, `PORT`, `RUST_LOG`, `DATABASE_URL` (with `.env` via dotenvy)
- **Database** – PostgreSQL in Docker (Compose), [sqlx](https://github.com/launchbadge/sqlx) pool and migrations
- **CORS** – permissive for development
- **Tracing** – request logging via `tower-http` and `tracing-subscriber`

## Prerequisites

- [Rust](https://www.rust-lang.org/) (stable)

## Getting started

```bash
# Clone the repo
git clone git@github.com:a-sushkevich/axum-api.git
cd axum-api

# Copy .env.example to .env and set DATABASE_URL (required)
cp .env.example .env

# Start PostgreSQL (Docker Compose)
docker compose up -d

# Run migrations (optional: app runs them on startup; or use sqlx-cli for local dev)
# cargo install sqlx-cli && sqlx migrate run

# Run the API
cargo run
```

Server listens on `http://127.0.0.1:3000` by default (override with `HOST` and `PORT`). Set `DATABASE_URL` to your Postgres connection string (use `localhost` when the API runs on the host; use `db` as host when the API runs in Docker).

## API overview

| Method | Path | Description |
|--------|------|-------------|
| GET | `/` | Simple welcome |
| GET | `/health` | Health check |
| GET | `/api/v1/users` | List users |
| POST | `/api/v1/users` | Create user (body: `{ "name", "email" }`) |
| GET | `/api/v1/users/{id}` | Get user by ID |
| DELETE | `/api/v1/users/{id}` | Delete user |

**API docs:** open [http://127.0.0.1:3000/swagger-ui](http://127.0.0.1:3000/swagger-ui) in a browser after starting the server.

## Project layout

```
src/
├── main.rs          # App setup, pool, migrations, router, OpenAPI doc registration
├── config.rs        # Config from env (HOST, PORT, RUST_LOG, DATABASE_URL)
├── error.rs         # ApiError and HTTP response mapping
├── models.rs        # User, CreateUser (shared by services and repositories)
├── state.rs         # AppState (config + user service)
├── repositories/
│   ├── mod.rs
│   └── user_repository.rs  # UserRepository trait + PgUserRepository
├── routes/
│   ├── mod.rs       # Route aggregation
│   ├── health.rs    # GET /health
│   └── v1/
│       ├── mod.rs
│       └── users.rs # User CRUD handlers + utoipa path docs
└── services/
    ├── mod.rs
    └── user_service.rs  # User business logic (delegates to UserRepository)
migrations/           # sqlx migrations (run on startup or via sqlx-cli)
compose.yaml         # PostgreSQL service for local dev
```

## License

MIT or Apache-2.0, at your option.
