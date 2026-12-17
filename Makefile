.PHONY: run check test fmt lint verify db-up db-down seed

# Rust
run:
	cargo run

check:
	cargo check

test:
	cargo test

fmt:
	cargo fmt

lint:
	cargo clippy -- -D warnings

verify: fmt check lint test

# Database
db-up:
	sudo docker compose up -d

db-down:
	sudo docker compose down

seed:
	sudo docker exec -i task-api-db psql -U taskapi -d taskapi < seeds/dev.sql
