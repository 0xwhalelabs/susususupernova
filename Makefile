.PHONY: setup lint test run-paper

setup:
	@echo "[setup] scaffold has no external deps yet"

lint:
	@bash scripts/lint.sh

test:
	@bash scripts/test.sh

run-paper:
	@cargo run --manifest-path engine/arb_engine/Cargo.toml -- --mode paper
