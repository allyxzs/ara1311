.PHONY: build test demo serve grafico assets check clean
build:
	cargo build --release
test:
	cargo test
demo: build
	./bin/ara1311 demo
serve: build
	./bin/ara1311 serve
grafico: build
	./bin/ara1311 grafico assets/grafico.svg
assets:
	python3 tools/make_assets.py
check: test
	cargo build --release
	./bin/ara1311 grafico /tmp/ara1311-grafico-check.svg
	diff assets/grafico.svg /tmp/ara1311-grafico-check.svg
	./bin/ara1311 demo > /dev/null
	./bin/ara1311 route exemplo/museu.json > /dev/null
clean:
	cargo clean
