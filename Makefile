.PHONY: build test demo serve grafico assets check clean
build:
	cargo build --release
test:
	cargo test
demo: build
	./bin/ara1143 demo
serve: build
	./bin/ara1143 serve
grafico: build
	./bin/ara1143 grafico assets/grafico.svg
assets:
	python3 tools/make_assets.py
check: test
	cargo build --release
	./bin/ara1143 grafico /tmp/ara1143-grafico-check.svg
	diff assets/grafico.svg /tmp/ara1143-grafico-check.svg
	./bin/ara1143 demo > /dev/null
	./bin/ara1143 support exemplo/ambientes.json > /dev/null
clean:
	cargo clean
