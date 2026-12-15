# ARA 699 — Central Suprema de Automações
.PHONY: build test demo serve grafico assets check clean

build:
	cargo build --release

test:
	cargo test

demo: build
	./bin/ara699 demo

serve: build
	./bin/ara699 serve

grafico: build
	./bin/ara699 grafico assets/grafico.svg

assets:
	python3 tools/make_assets.py

check: test
	cargo build --release
	./bin/ara699 grafico /tmp/ara699-grafico-check.svg
	diff assets/grafico.svg /tmp/ara699-grafico-check.svg
	./bin/ara699 demo > /dev/null
	./bin/ara699 buscar automacao > /dev/null

clean:
	cargo clean
