# FirstFront AI Brain - Makefile
# Common development tasks

.PHONY: help build test lint fmt check clean dev up down logs migrate tenant-create serve test-all

# Default target
help:
	@echo "FirstFront AI Brain - Development Commands"
	@echo ""
	@echo "Setup:"
	@echo "  make init           - Initialize new project"
	@echo "  make up             - Start all services (docker-compose)"
	@echo "  make down           - Stop all services"
	@echo "  make logs           - View service logs"
	@echo ""
	@echo "Database:"
	@echo "  make migrate        - Run database migrations"
	@echo "  make migrate-create NAME=name - Create new migration"
	@echo "  make db-shell       - Open PostgreSQL shell"
	@echo ""
	@echo "Development:"
	@echo "  make build          - Build all crates (release)"
	@echo "  make test           - Run all tests"
	@echo "  make test-all       - Run tests with all features"
	@echo "  make lint           - Run clippy and format check"
	@echo "  make fmt            - Format code"
	@echo "  make check          - Run all checks (lint + test)"
	@echo ""
	@echo "Tenant Management:"
	@echo "  make tenant-create  - Create tenant from config/tenant.toml"
	@echo "  make tenant-list    - List all tenants"
	@echo ""
	@echo "Server:"
	@echo "  make serve          - Start API server (development)"
	@echo "  make serve-prod     - Start API server (production build)"
	@echo ""
	@echo "Voice:"
	@echo "  make voice-start    - Start voice capture (hotkey)"
	@echo "  make voice-transcribe FILE=path - Transcribe audio file"
	@echo ""
	@echo "Brain:"
	@echo "  make brain-context  - Load and display brain context"
	@echo "  make brain-files    - List brain files"
	@echo ""
	@echo "Docker:"
	@echo "  make docker-build   - Build Docker images"
	@echo "  make docker-push    - Push Docker images"
	@echo ""
	@echo "Cleanup:"
	@echo "  make clean          - Clean build artifacts"
	@echo "  make clean-all      - Clean everything including Docker volumes"

# =============================================================================
# Setup
# =============================================================================

init:
	@echo "🚀 Initializing FirstFront AI Brain project..."
	@cargo run --bin ff init $(or $(NAME),firstfront-project) $(or $(DIR),.)

up:
	@echo "🐳 Starting services..."
	@docker compose up -d
	@echo "⏳ Waiting for services to be healthy..."
	@sleep 10
	@make health-check

down:
	@echo "🛑 Stopping services..."
	@docker compose down

logs:
	@docker compose logs -f

health-check:
	@echo "🔍 Checking service health..."
	@docker compose ps
	@curl -sf http://localhost:3000/api/v1/health > /dev/null && echo "✅ API healthy" || echo "❌ API not ready"
	@curl -sf http://localhost:9000/api/v3/health/ > /dev/null && echo "✅ Authentik healthy" || echo "⏳ Authentik starting"
	@curl -sf http://localhost:11434/api/tags > /dev/null && echo "✅ Ollama healthy" || echo "⏳ Ollama starting"
	@curl -sf http://localhost:8080/health > /dev/null && echo "✅ Whisper healthy" || echo "⏳ Whisper starting"

# =============================================================================
# Database
# =============================================================================

migrate:
	@echo "📦 Running migrations..."
	@cargo run --bin ff migrate run

migrate-create:
	@if [ -z "$(NAME)" ]; then echo "Usage: make migrate-create NAME=migration_name"; exit 1; fi
	@echo "📝 Creating migration: $(NAME)"
	@cargo run --bin ff migrate create $(NAME)

db-shell:
	@docker exec -it firstfront-postgres psql -U postgres -d firstfront

db-reset:
	@echo "⚠️  This will destroy all data! Press Ctrl+C to cancel..."
	@sleep 5
	@docker compose down -v
	@docker compose up -d postgres redis
	@sleep 5
	@make migrate

# =============================================================================
# Development
# =============================================================================

build:
	@echo "🔨 Building release..."
	@cargo build --workspace --release --all-targets

build-debug:
	@echo "🔨 Building debug..."
	@cargo build --workspace --all-targets

test:
	@echo "🧪 Running tests..."
	@cargo test --workspace --all-targets

test-all:
	@echo "🧪 Running all tests with all features..."
	@cargo test --workspace --all-targets --all-features

lint:
	@echo "🔍 Running linter..."
	@cargo fmt --all -- --check
	@cargo clippy --workspace --all-targets --all-features -- -D warnings

fmt:
	@echo "✨ Formatting code..."
	@cargo fmt --all

check: lint test
	@echo "✅ All checks passed"

# =============================================================================
# Tenant Management
# =============================================================================

tenant-create:
	@echo "👤 Creating tenant..."
	@cargo run --bin ff tenant create --config config/tenant.toml

tenant-list:
	@cargo run --bin ff tenant list

tenant-show:
	@if [ -z "$(ID)" ]; then echo "Usage: make tenant-show ID=tenant-id"; exit 1; fi
	@cargo run --bin ff tenant show $(ID)

tenant-delete:
	@if [ -z "$(ID)" ]; then echo "Usage: make tenant-delete ID=tenant-id"; exit 1; fi
	@cargo run --bin ff tenant delete $(ID)

# =============================================================================
# Server
# =============================================================================

serve:
	@echo "🚀 Starting development server..."
	@RUST_LOG=debug cargo run --bin ff serve -- --port 3000

serve-prod:
	@echo "🚀 Starting production server..."
	@cargo build --release --bin ff
	@./target/release/ff serve --port 3000

serve-docker:
	@docker compose up -d api

# =============================================================================
# Voice
# =============================================================================

voice-start:
	@echo "🎤 Starting voice capture (Press Super+V to record)..."
	@cargo run --bin ff voice start

voice-transcribe:
	@if [ -z "$(FILE)" ]; then echo "Usage: make voice-transcribe FILE=path/to/audio.wav"; exit 1; fi
	@cargo run --bin ff voice transcribe $(FILE)

# =============================================================================
# Brain
# =============================================================================

brain-context:
	@cargo run --bin ff brain context

brain-files:
	@cargo run --bin ff brain files

brain-correct:
	@if [ -z "$(FILE)" ] || [ -z "$(OLD)" ] || [ -z "$(NEW)" ]; then echo "Usage: make brain-correct FILE=path OLD=text NEW=text"; exit 1; fi
	@cargo run --bin ff brain correct $(FILE) "$(OLD)" "$(NEW)"

brain-apply:
	@if [ -z "$(FILE)" ] || [ -z "$(NEW)" ]; then echo "Usage: make brain-apply FILE=path NEW=text"; exit 1; fi
	@cargo run --bin ff brain apply $(FILE) "$(NEW)"

# =============================================================================
# Docker
# =============================================================================

docker-build:
	@echo "🐳 Building Docker images..."
	@docker build -f Dockerfile.api -t firstfront/ai-brain:latest .
	@docker build -f Dockerfile.cli -t firstfront/ai-brain-cli:latest .

docker-push:
	@echo "📤 Pushing Docker images..."
	@docker push firstfront/ai-brain:latest
	@docker push firstfront/ai-brain-cli:latest

docker-shell:
	@docker run -it --rm firstfront/ai-brain:latest /bin/bash

# =============================================================================
# Cleanup
# =============================================================================

clean:
	@echo "🧹 Cleaning build artifacts..."
	@cargo clean
	@rm -rf target/

clean-all:
	@echo "🧹 Cleaning everything..."
	@make down
	@docker compose down -v --remove-orphans
	@docker system prune -f
	@cargo clean
	@rm -rf target/
	@rm -rf brain/*/
	@rm -rf .firstfront/

# =============================================================================
# CI/CD
# =============================================================================

ci: check
	@echo "✅ CI checks passed"

cd: docker-build docker-push
	@echo "🚀 CD pipeline complete"

# =============================================================================
# Helpers
# =============================================================================

or = $(if $(filter-out undefined,$(origin $(1))),$($(1)),$(2))

# Generate documentation
docs:
	@cargo doc --workspace --no-deps --document-private-items
	@echo "📚 Documentation generated in target/doc/"

# Security audit
audit:
	@cargo install cargo-audit --locked 2>/dev/null || true
	@cargo audit --workspace
	@cargo install cargo-deny --locked 2>/dev/null || true
	@cargo deny check licenses advisories bans sources

# Update dependencies
update-deps:
	@cargo update --workspace
	@cargo tree -d --workspace

# Show dependency tree
deps:
	@cargo tree --workspace

# Show outdated dependencies
outdated:
	@cargo install cargo-outdated --locked 2>/dev/null || true
	@cargo outdated --workspace