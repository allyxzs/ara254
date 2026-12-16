# ARA 254 — Vaquinhas Transparentes
.PHONY: build test demo serve grafico assets check clean

build:
	cargo build --release

test:
	cargo test

demo: build
	./bin/ara254 demo

serve: build
	./bin/ara254 serve

grafico: build
	./bin/ara254 grafico assets/grafico.svg

assets:
	python3 tools/make_assets.py

check: test grafico
	./bin/ara254 grafico /tmp/grafico-254.svg
	diff assets/grafico.svg /tmp/grafico-254.svg
	./bin/ara254 demo > /dev/null
	./bin/ara254 analisar exemplo/vaquinha.jsonl > /dev/null

clean:
	cargo clean
