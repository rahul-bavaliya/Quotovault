SHELL := /bin/bash

.PHONY: help dev run run-bg pause resume stop restart logs logs-err check test clean

LOG_DIR  := .logs
BIN_NAME := Quotovault
BIN_PATH := target/debug/$(BIN_NAME)
TODAY    := $(shell date +%F)
APP_LOG   = $(LOG_DIR)/quotovault-$(TODAY).log
ERR_LOG   = $(LOG_DIR)/quotovault-$(TODAY).err

# Default target when you just run `make`
help:
	@echo "Quotovault Dev Commands:"
	@echo "  make dev       - Start server with hot reload + save & show logs"
	@echo "  make run       - Run server once + save & show logs"
	@echo "  make run-bg    - Run server in background writing to today's log file"
	@echo "  make pause     - Pause running server process (SIGSTOP)"
	@echo "  make resume    - Resume paused server process (SIGCONT)"
	@echo "  make stop      - Gracefully stop running server (SIGTERM), fallback SIGKILL"
	@echo "  make restart   - Stop then start server normally"
	@echo "  make logs      - Print recent logs and stay open for live updates"
	@echo "  make logs-err  - Print recent error logs and stay open for live updates"
	@echo "  make check     - Fast compile check across all targets"
	@echo "  make test      - Run cargo test suite"
	@echo "  make clean     - Remove Cargo build artifacts and logs"

# 1. Hot reload dev mode: streams in terminal AND appends to today's log files
dev:
	@mkdir -p $(LOG_DIR)
	@set -o pipefail; cargo watch -q -c -w src -s "pkill -x $(BIN_NAME) 2>/dev/null || true; sleep 0.3; cargo run" > >(tee -a "$(LOG_DIR)/quotovault-$$(date +%F).log") 2> >(tee -a "$(LOG_DIR)/quotovault-$$(date +%F).err" >&2)

# 2. Normal single run: streams in terminal AND appends to today's log files
run:
	@mkdir -p $(LOG_DIR)
	@set -o pipefail; cargo run > >(tee -a "$(LOG_DIR)/quotovault-$$(date +%F).log") 2> >(tee -a "$(LOG_DIR)/quotovault-$$(date +%F).err" >&2)

# 3. Run in background and write stdout/stderr to today's log files
run-bg:
	@mkdir -p $(LOG_DIR)
	@nohup bash -c 'set -o pipefail; cargo watch -q -c -w src -s "pkill -x $(BIN_NAME) 2>/dev/null || true; sleep 0.3; cargo run"' >"$(LOG_DIR)/quotovault-$$(date +%F).log" 2>"$(LOG_DIR)/quotovault-$$(date +%F).err" &
	@echo "Started in background with hot reload. Logs: $(APP_LOG) | Errors: $(ERR_LOG)"

# 4. Pause running process (freezes execution without killing it)
pause:
	@pkill -STOP -x $(BIN_NAME) || pkill -STOP -f "cargo-watch" || echo "No matching process to pause"

# 5. Resume paused process
resume:
	@pkill -CONT -x $(BIN_NAME) || pkill -CONT -f "cargo-watch" || echo "No matching process to resume"

# 6. Stop running server / watcher (SIGTERM first, then SIGKILL if still alive)
stop:
	@pkill -TERM -x $(BIN_NAME) 2>/dev/null || true
	@pkill -TERM -f "cargo-watch" 2>/dev/null || true
	@sleep 0.5
	@pkill -KILL -x $(BIN_NAME) 2>/dev/null || true
	@pkill -KILL -f "cargo-watch" 2>/dev/null || true

# 7. Restart normal run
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