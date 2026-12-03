SHELL := /bin/bash

.PHONY: help dev run run-bg pause resume stop restart logs logs-err check test clean ensure-db db-up db-down db-logs db-psql

LOG_DIR      := .logs
BIN_NAME     := Quotovault
BIN_PATH     := target/debug/$(BIN_NAME)
TODAY        := $(shell date +%F)
APP_LOG       = $(LOG_DIR)/quotovault-$(TODAY).log
ERR_LOG       = $(LOG_DIR)/quotovault-$(TODAY).err

COMPOSE_FILE ?= docker-compose.yml
DB_SERVICE   ?= db
DB_CONTAINER ?= quotovault-postgres-db-container

# Default target when you just run `make`
help:
	@echo "Quotovault Dev Commands:"
	@echo "  make dev       - Ensure DB is up, then start server with hot reload + logs"
	@echo "  make run       - Ensure DB is up, then run server once + logs"
	@echo "  make run-bg    - Ensure DB is up, then run server in background with hot reload"
	@echo "  make pause     - Pause running server process and PostgreSQL container"
	@echo "  make resume    - Unpause PostgreSQL container and resume server process"
	@echo "  make stop      - Stop server/watcher and stop PostgreSQL service (keeps data)"
	@echo "  make restart   - Stop server & DB, then start DB & server normally"
	@echo "  make logs      - Print recent logs and stay open for live updates"
	@echo "  make logs-err  - Print recent error logs and stay open for live updates"
	@echo "  make check     - Fast compile check across all targets"
	@echo "  make test      - Run cargo test suite"
	@echo "  make clean     - Remove Cargo build artifacts and logs"
	@echo "  make ensure-db - Check if PostgreSQL container is healthy; start if needed"
	@echo "  make db-up     - Start PostgreSQL container and wait until healthy"
	@echo "  make db-down   - Stop and remove PostgreSQL container"
	@echo "  make db-logs   - Tail PostgreSQL container logs"
	@echo "  make db-psql   - Open interactive psql shell inside PostgreSQL container"

# Check if PostgreSQL is running & healthy; start via Docker Compose if not
ensure-db:
	@if [ -f .env ]; then set -a; . ./.env; set +a; fi; \
	status=$$(docker inspect --format='{{if .State.Running}}{{if .State.Health}}{{.State.Health.Status}}{{else}}healthy{{end}}{{else}}stopped{{end}}' "$(DB_CONTAINER)" 2>/dev/null || echo "missing"); \
	if [ "$$status" != "healthy" ]; then \
		echo "PostgreSQL status: $$status — starting $(DB_SERVICE) via Docker Compose..."; \
		docker compose -f "$(COMPOSE_FILE)" up -d --wait "$(DB_SERVICE)"; \
	else \
		echo "PostgreSQL ($(DB_CONTAINER)) is already healthy."; \
	fi

db-up:
	@if [ -f .env ]; then set -a; . ./.env; set +a; fi; \
	docker compose -f "$(COMPOSE_FILE)" up -d --wait "$(DB_SERVICE)"

db-down:
	@if [ -f .env ]; then set -a; . ./.env; set +a; fi; \
	docker compose -f "$(COMPOSE_FILE)" down

db-logs:
	@if [ -f .env ]; then set -a; . ./.env; set +a; fi; \
	docker compose -f "$(COMPOSE_FILE)" logs -f "$(DB_SERVICE)"

db-psql: ensure-db
	@if [ -f .env ]; then set -a; . ./.env; set +a; fi; \
	docker exec -it "$(DB_CONTAINER)" psql -U "$${POSTGRES_USER:-quotovault_user}" -d "$${POSTGRES_DB:-quotovault_db}"

# 1. Hot reload dev mode: streams in terminal AND appends to today's log files
dev: ensure-db
	@mkdir -p $(LOG_DIR)
	@set -o pipefail; cargo watch -q -c -w src -s "pkill -x $(BIN_NAME) 2>/dev/null || true; sleep 0.3; cargo run" > >(tee -a "$(LOG_DIR)/quotovault-$$(date +%F).log") 2> >(tee -a "$(LOG_DIR)/quotovault-$$(date +%F).err" >&2)

# 2. Normal single run: streams in terminal AND appends to today's log files
run: ensure-db
	@mkdir -p $(LOG_DIR)
	@set -o pipefail; cargo run > >(tee -a "$(LOG_DIR)/quotovault-$$(date +%F).log") 2> >(tee -a "$(LOG_DIR)/quotovault-$$(date +%F).err" >&2)

# 3. Run in background and write stdout/stderr to today's log files
run-bg: ensure-db
	@mkdir -p $(LOG_DIR)
	@nohup bash -c 'set -o pipefail; cargo watch -q -c -w src -s "pkill -x $(BIN_NAME) 2>/dev/null || true; sleep 0.3; cargo run"' >"$(LOG_DIR)/quotovault-$$(date +%F).log" 2>"$(LOG_DIR)/quotovault-$$(date +%F).err" &
	@echo "Started in background with hot reload. Logs: $(APP_LOG) | Errors: $(ERR_LOG)"

# 4. Pause running app process and PostgreSQL container
pause:
	@pkill -STOP -x $(BIN_NAME) || pkill -STOP -f "cargo-watch" || echo "No matching app process to pause"
	@docker pause "$(DB_CONTAINER)" 2>/dev/null || echo "PostgreSQL container not running to pause"

# 5. Unpause PostgreSQL container and resume app process
resume:
	@docker unpause "$(DB_CONTAINER)" 2>/dev/null || true
	@pkill -CONT -x $(BIN_NAME) || pkill -CONT -f "cargo-watch" || echo "No matching app process to resume"

# 6. Stop running server / watcher and PostgreSQL service (preserves volume data)
stop:
	@pkill -TERM -x $(BIN_NAME) 2>/dev/null || true
	@pkill -TERM -f "cargo-watch" 2>/dev/null || true
	@sleep 0.5
	@pkill -KILL -x $(BIN_NAME) 2>/dev/null || true
	@pkill -KILL -f "cargo-watch" 2>/dev/null || true
	@if [ -f .env ]; then set -a; . ./.env; set +a; fi; \
	docker compose -f "$(COMPOSE_FILE)" stop "$(DB_SERVICE)" 2>/dev/null || true

# 7. Restart DB + server cleanly
restart: stop run

# 8. Show recent lines and stay alive streaming new logs (press Ctrl+C to exit)
logs:
	@mkdir -p $(LOG_DIR)
	@f="$(LOG_DIR)/quotovault-$$(date +%F).log"; touch "$$f"; tail -n 50 -f "$$f"

logs-err:
	@mkdir -p $(LOG_DIR)
	@f="$(LOG_DIR)/quotovault-$$(date +%F).err"; touch "$$f"; tail -n 50 -f "$$f"

# 9. Compile check, tests, and cleanup
check:
	cargo check --all-targets

test:
	cargo test

clean:
	cargo clean
	@rm -rf $(LOG_DIR)