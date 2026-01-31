# axum-api

A REST API built with [Axum](https://github.com/tokio-rs/axum) (Rust). Includes a versioned users API, health check, OpenAPI/Swagger docs, and config from environment.

## Features

- **Axum 0.8** – HTTP server and routing
- **Health check** – `GET /health`
- **Users API (v1)** – CRUD at `/api/v1/users` (in-memory store)
- **OpenAPI / Swagger UI** – Docs at `/swagger-ui`, spec at `/api-docs/openapi.json` ([utoipa](https://docs.rs/utoipa) + utoipa-swagger-ui)
- **Config from env** – `HOST`, `PORT`, `RUST_LOG` (with `.env` via dotenvy)
- **CORS** – permissive for development
- **Tracing** – request logging via `tower-http` and `tracing-subscriber`

## Prerequisites

- [Rust](https://www.rust-lang.org/) (stable)

## Getting started

```bash
# Clone the repo
git clone git@github.com:a-sushkevich/axum-api.git
cd axum-api

# Optional: copy .env.example to .env and adjust
cp .env.example .env

# Run
cargo run
```

Server listens on `http://127.0.0.1:3000` by default (override with `HOST` and `PORT`).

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
├── main.rs          # App setup, router, OpenAPI doc registration
├── config.rs        # Config from env (HOST, PORT, RUST_LOG)
├── error.rs         # ApiError and HTTP response mapping
├── state.rs         # AppState (config + user service)
├── routes/
│   ├── mod.rs       # Route aggregation
│   ├── health.rs    # GET /health
│   └── v1/
│       ├── mod.rs
│       └── users.rs # User CRUD handlers + utoipa path docs
└── services/
    ├── mod.rs
    └── user_service.rs  # In-memory user store (User, CreateUser)
```

## License

MIT or Apache-2.0, at your option.
