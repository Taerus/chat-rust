backend_dir := "apps/backend"
bff_dir := "apps/bff"
front_dir := "apps/frontend"

# Démarre le backend
backend-run:
    cd {{backend_dir}} && cargo run -p api

# Démarre le backend en mode dev:
backend-dev:
    cd {{backend_dir}} && cargo watch -c -x run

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
    cd {{backend_dir}} && cargo sqlx prepare --workspace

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

# Lance le conteneur keycloak
keycloak-up:
    docker compose up -d keycloak

alias kc-up := keycloak-up