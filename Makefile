# Commandes de PULSE V1 (spec/hosting.md, spec/testing.md). `make` seul affiche l'aide.
SHELL := /bin/bash
.DEFAULT_GOAL := help

# Variables d'environnement locales (.env, jamais versionné).
-include .env
export

DB_NAME ?= pulse

.PHONY: help setup db migrate seed seed-remote api dev auth-down auth-up auth-down-remote auth-up-remote desktop test e2e fmt lint deny web secrets check

help: ## Affiche cette aide
	@grep -hE '^[a-z0-9-]+:.*## ' $(MAKEFILE_LIST) | awk -F':.*## ' '{printf "  make %-17s %s\n", $$1, $$2}'

setup: ## Prépare le poste : .env, hook Git, base locale
	@test -f .env || { cp .env.example .env; echo ".env créé depuis .env.example"; }
	@git config core.hooksPath .githooks
	@command -v cargo >/dev/null || { echo "Rust manquant : installer rustup (spec/hosting.md)"; exit 1; }
	@command -v psql >/dev/null || { echo "PostgreSQL manquant (Postgres.app ou brew install postgresql@16)"; exit 1; }
	@command -v pnpm >/dev/null || { echo "pnpm manquant : corepack enable (ou npm i -g pnpm)"; exit 1; }
	@# Jeton local de /__control (503 à la demande), propre à chaque poste (F1-R12).
	@grep -q '^AUTH_SIM_CONTROL_TOKEN=.' .env || { \
		sed -i.bak "s/^AUTH_SIM_CONTROL_TOKEN=.*/AUTH_SIM_CONTROL_TOKEN=$$(openssl rand -hex 16)/" .env && rm -f .env.bak; \
		echo "Jeton de pilotage du simulateur ajouté à .env"; }
	@$(MAKE) --no-print-directory db migrate
	cd apps/web && pnpm install --frozen-lockfile
	@echo "Poste prêt : make seed, puis make dev."

db: ## Crée la base locale si elle n'existe pas
	@psql -d postgres -Atc "SELECT 1 FROM pg_database WHERE datname = '$(DB_NAME)'" | grep -q 1 \
		|| createdb $(DB_NAME) && echo "Base $(DB_NAME) disponible."

migrate: ## Applique les migrations SQL sur DATABASE_URL
	cargo run --quiet -p pulse-api -- migrate

seed: migrate ## Efface les données et recharge HAC-DATA-001 (avant chaque démo)
	cargo run --quiet -p pulse-api -- seed --reset

seed-remote: ## Recharge HAC-DATA-001 sur la base en ligne, après confirmation (production, ou ENV=staging)
	@file=.env.$(or $(ENV),production); \
		test -f "$$file" || { echo "$$file manquant : y mettre DATABASE_URL, copiée depuis la console Neon (spec/hosting.md)."; exit 1; }; \
		DATABASE_URL=$$(grep '^DATABASE_URL=' "$$file" | cut -d= -f2- | tr -d "\"'"); export DATABASE_URL; \
		test -n "$$DATABASE_URL" || { echo "DATABASE_URL vide dans $$file."; exit 1; }; \
		host=$${DATABASE_URL#*@}; host=$${host%%[/:?]*}; \
		read -r -p "Effacer toutes les données PULSE de $$host et recharger le seed ? Taper « oui » : " answer; \
		[ "$$answer" = oui ] || { echo "Abandon, rien n'a changé."; exit 1; }; \
		cargo run --quiet -p pulse-api -- migrate && cargo run --quiet -p pulse-api -- seed --reset

api: ## Lance pulse-api sur :8080 (API + site compilé)
	cargo run -p pulse-api

dev: ## Simulateur :8081, API :8080 et Vite :5173 (ouvrir http://localhost:5173), Ctrl+C arrête tout
	cargo build -p auth-simulator -p pulse-api
	@trap 'kill 0' INT TERM EXIT; \
		cargo run --quiet -p auth-simulator & \
		cargo run --quiet -p pulse-api & \
		(cd apps/web && pnpm exec vite) & \
		wait

auth-down: ## Le simulateur local répond 503 (REC-04), sans redémarrer
	@curl -fsS -X POST "http://localhost:$(AUTH_SIM_PORT)/__control/availability" \
		-H "X-Control-Token: $(AUTH_SIM_CONTROL_TOKEN)" -H 'Content-Type: application/json' \
		-d '{"available":false}' >/dev/null && echo "Simulateur indisponible (503)."

auth-up: ## Rétablit le simulateur local
	@curl -fsS -X POST "http://localhost:$(AUTH_SIM_PORT)/__control/availability" \
		-H "X-Control-Token: $(AUTH_SIM_CONTROL_TOKEN)" -H 'Content-Type: application/json' \
		-d '{"available":true}' >/dev/null && echo "Simulateur disponible."

# En ligne, le simulateur n'est joignable que sur le réseau privé de Railway : la commande
# s'exécute dans son conteneur (railway ssh), avec son port et son jeton (spec/hosting.md).
# ENV est obligatoire (`make auth-down-remote ENV=staging`). Pas RAILWAY_ENV : la CLI Railway la lit et refuse la session.
# L'image Railway n'a pas curl : la requête passe par /dev/tcp de bash.
REMOTE_AVAILABILITY = railway ssh --service auth-simulator --environment $(ENV) -- bash -c \
	'body="{\"available\":$(1)}"; exec 3<>"/dev/tcp/localhost/$${AUTH_SIM_PORT:-8081}" || exit 1; \
	printf "POST /__control/availability HTTP/1.1\r\nHost: localhost\r\nX-Control-Token: %s\r\nContent-Type: application/json\r\nContent-Length: %d\r\nConnection: close\r\n\r\n%s" \
	"$$AUTH_SIM_CONTROL_TOKEN" "$$(printf %s "$$body" | wc -c)" "$$body" >&3; \
	read -r _ status _ <&3; [ "$$status" -ge 200 ] && [ "$$status" -lt 300 ]'
REMOTE_READY = command -v railway >/dev/null || { echo "CLI Railway manquante : brew install railway, puis railway login, railway link et railway ssh keys add."; exit 1; }; \
	[ -n "$(ENV)" ] || { echo "Préciser l'environnement : ENV=staging ou ENV=production."; exit 1; }

auth-down-remote: ## Le simulateur en ligne répond 503 (REC-04), sans redéployer (ENV=staging ou production)
	@$(REMOTE_READY)
	@$(call REMOTE_AVAILABILITY,false) && echo "Simulateur en ligne indisponible (503)." \
		|| { echo "Échec. Secours : AUTH_SIM_UNAVAILABLE=true sur le service (redéploiement en 20 s environ)."; exit 1; }

auth-up-remote: ## Rétablit le simulateur en ligne (ENV=staging ou production)
	@$(REMOTE_READY)
	@$(call REMOTE_AVAILABILITY,true) && echo "Simulateur en ligne disponible." \
		|| { echo "Échec. Secours : retirer AUTH_SIM_UNAVAILABLE du service."; exit 1; }

desktop: ## App Tauri (macOS) qui charge PULSE_URL, http://localhost:5173 par défaut (lancer make dev avant)
	@[ "$$(uname)" = Darwin ] || { echo "L'app desktop ne se construit que sur macOS (spec/hosting.md)."; exit 1; }
	cd apps/desktop/src-tauri && cargo run --quiet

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
