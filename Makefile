ENV_FILE := .env
STATIC_DIR := frontend/static
CURL := curl -fsSL

.DEFAULT_GOAL := help
.DELETE_ON_ERROR:
.PHONY: help setup static check run up watch build run-release

help:
	@awk 'BEGIN {FS = ":.*## "} /^[a-zA-Z0-9_-]+:.*## / {printf "%-12s %s\n", $$1, $$2}' $(MAKEFILE_LIST)

setup: ## create env file if missing
	@if [ ! -f "$(ENV_FILE)" ]; then \
		cp .env.example "$(ENV_FILE)"; \
		chmod 600 "$(ENV_FILE)"; \
		echo "created $(ENV_FILE)"; \
		echo "Configure the necessary paths in $(ENV_FILE), then re-run your command."; \
		exit 1; \
	fi

static: $(STATIC_DIR)/htmx.min.js $(STATIC_DIR)/bulma.min.css $(STATIC_DIR)/sse.js ## download static assets

$(STATIC_DIR):
	@mkdir -p $@

$(STATIC_DIR)/htmx.min.js: | $(STATIC_DIR)
	$(CURL) -o $@ https://cdn.jsdelivr.net/npm/htmx.org@2.0.10/dist/htmx.min.js

$(STATIC_DIR)/bulma.min.css: | $(STATIC_DIR)
	$(CURL) -o $@ https://cdn.jsdelivr.net/npm/bulma@1.0.4/css/bulma.min.css

$(STATIC_DIR)/sse.js: | $(STATIC_DIR)
	$(CURL) -o $@ https://unpkg.com/htmx-ext-sse@2.2.1/sse.js

check: ## cargo check
	cargo check

run: ## cargo run
	cargo run

up: setup static run ## setup + cargo run

watch: ## auto reload on change (dev)
	cargo watch -x run

build: ## release build
	cargo build --release

run-release: build ## build and run release binary
	./target/release/ytdl-ui
