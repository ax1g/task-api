
.PHONY: run check test test-api fmt fmt-check lint verify \
        db-up db-down db-logs db-shell seed

# Rust
run:
	cargo run

check:
	cargo check --all-targets

test:
	cargo test --all-targets

test-api:
	cargo test --test api

fmt:
	cargo fmt

fmt-check:
	cargo fmt --check

lint:
	cargo clippy --all-targets --all-features -- -D warnings

verify: fmt-check check lint test

# Database
db-up:
	docker compose up -d

db-down:
	docker compose down

db-logs:
	docker compose logs -f db

db-shell:
	docker compose exec db psql -U taskapi -d taskapi

seed:
	docker compose exec -T db psql -v ON_ERROR_STOP=1 -U taskapi -d taskapi < seeds/dev.sql
