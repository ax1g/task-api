# task-api

A small task API built with Rust, Axum, and SQLx (Postgres).

## What it has

- `GET /health`
- `POST /tasks`, `GET /tasks` (supports `limit` and `offset`)
- `GET /tasks/{id}`, `PATCH /tasks/{id}`, `DELETE /tasks/{id}`

## Run locally

Start Postgres:

```bash
make db-up
```

Create a `.env` (see `.env.example`) and set `DATABASE_URL`, then run:

```bash
make run
```

Migrations run on startup.

## Dev commands

```bash
make check
make test
make lint
make verify
```
