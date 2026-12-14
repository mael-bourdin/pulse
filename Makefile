# Commandes de PULSE V1 (spec/hosting.md, spec/testing.md). `make` seul affiche l'aide.
SHELL := /bin/bash
.DEFAULT_GOAL := help

# Variables d'environnement locales (.env, jamais versionné).
-include .env
export

DB_NAME ?= pulse

.PHONY: help setup db migrate seed api test e2e fmt lint deny web secrets check

help: ## Affiche cette aide
	@grep -hE '^[a-z0-9-]+:.*## ' $(MAKEFILE_LIST) | awk -F':.*## ' '{printf "  make %-12s %s\n", $$1, $$2}'

setup: ## Prépare le poste : .env, hook Git, base locale
	@test -f .env || { cp .env.example .env; echo ".env créé depuis .env.example"; }
	@git config core.hooksPath .githooks
	@command -v cargo >/dev/null || { echo "Rust manquant : installer rustup (spec/hosting.md)"; exit 1; }
	@command -v psql >/dev/null || { echo "PostgreSQL manquant (Postgres.app ou brew install postgresql@16)"; exit 1; }
	@$(MAKE) --no-print-directory db migrate
	@echo "Poste prêt."

db: ## Crée la base locale si elle n'existe pas
	@psql -d postgres -Atc "SELECT 1 FROM pg_database WHERE datname = '$(DB_NAME)'" | grep -q 1 \
		|| createdb $(DB_NAME) && echo "Base $(DB_NAME) disponible."

migrate: ## Applique les migrations SQL sur DATABASE_URL
	cargo run --quiet -p pulse-api -- migrate

seed: migrate ## Efface les données et recharge HAC-DATA-001 (avant chaque démo)
	cargo run --quiet -p pulse-api -- seed --reset

api: ## Lance pulse-api sur :8080 (API + site compilé)
	cargo run -p pulse-api

test: ## Tests unitaires, de contrat et d'intégration (PostgreSQL local requis)
	cargo test --workspace

e2e: ## Compile, lance la stack sur :18080 et :18081, puis Playwright (base pulse_e2e, créée au besoin)
	cd apps/web && pnpm install --frozen-lockfile && pnpm exec playwright install chromium webkit && pnpm run build
	cargo build -p pulse-api -p auth-simulator
	cd apps/web && pnpm exec playwright test --config ../../e2e/playwright.config.ts

fmt: ## Formate le code Rust
	cargo fmt --all

lint: ## Format, clippy et indépendance de pulse-api vis-à-vis du simulateur, comme le job rust
	cargo fmt --all --check
	cargo clippy --workspace --all-targets -- -D warnings
	@deps=$$(cargo tree -p pulse-api --prefix none) || exit 1; \
		! grep -q '^auth-simulator ' <<<"$$deps" \
		|| { echo "pulse-api dépend de auth-simulator : il doit passer par HTTP uniquement (ADR-12)."; exit 1; }

deny: ## Licences, sources et vulnérabilités des crates (cargo deny)
	@command -v cargo-deny >/dev/null || { echo "cargo-deny manquant : cargo install --locked cargo-deny"; exit 1; }
	cargo deny check

web: ## Lint, types, audit et build du front, comme le job web
	@command -v pnpm >/dev/null || { echo "pnpm manquant : corepack enable (ou npm i -g pnpm)"; exit 1; }
	@if [ -f apps/web/pnpm-lock.yaml ]; then \
		cd apps/web && pnpm install --frozen-lockfile && pnpm run --if-present lint \
		&& pnpm run --if-present typecheck && pnpm audit --prod && pnpm run build; \
	else echo "apps/web absent : rien à vérifier."; fi

secrets: ## Fuites de secrets dans tout l'historique (gitleaks), comme le job secrets
	@command -v gitleaks >/dev/null || { echo "gitleaks manquant : brew install gitleaks"; exit 1; }
	gitleaks git --no-banner --redact .

check: lint deny web secrets test ## Miroir local de la CI, à lancer avant chaque push
