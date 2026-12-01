backend_dir := justfile_directory() / "apps/backend"
bff_dir := justfile_directory() / "apps/bff"
front_dir := justfile_directory() / "apps/frontend"

# Démarre le backend
backend-run:
    cd {{backend_dir}} && cargo run -p api

# Démarre le backend en mode dev:
backend-dev:
    cd {{backend_dir}} && cargo watch -c -x run

backend-test:
    cd {{backend_dir}} && \
    DATABASE_URL="postgres://app_test:test_password@localhost:5434/chat_test" \
    SQLX_OFFLINE=true \
    cargo test --workspace

# Démarre le back for front
bff-run:
    cd {{bff_dir}} && cargo run -p api

# Démarre le back for front en mode dev:
bff-dev:
    cd {{bff_dir}} && cargo watch -c -x run

# Démarre le back for front en mode dev:
front-dev:
    cd {{front_dir}} && npm run dev

sqlx-prepare:
    cd {{backend_dir}} && cargo sqlx prepare --workspace -- --all-targets

sqlx-check:
    cd {{backend_dir}} && cargo sqlx prepare --workspace --check

# Lance le conteneur Postgres
db-up:
	docker compose up -d postgres

# Arrête Postgres et détruit les volumes (réinitialisation complète)
db-clean:
	docker compose down -v postgres

# Applique les migrations SQLx
db-migrate:
	sqlx migrate run --source {{backend_dir}}/migrations

# Injecte le dataset de dev
db-seed:
	docker exec -i chat_postgres psql -U app -d chat_dev < {{backend_dir}}/seeds/dev_dataset.sql

# Réinitialise la base depuis zéro (Drop, Create, Migrate, Seed)
db-reset: db-clean db-up
	@echo "En attente du démarrage de Postgres..."
	@sleep 2
	sqlx database create
	just db-migrate
	just db-seed

test-db-up:
    docker compose up -d postgres-test

# Lance le conteneur keycloak
keycloak-up:
    docker compose up -d keycloak

alias kc-up := keycloak-up