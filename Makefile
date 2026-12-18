.PHONY: build test demo grafico serve assets check clean
build:
	cargo build --release
test:
	cargo test
demo:
	./bin/ara1955 demo
grafico:
	./bin/ara1955 grafico assets/grafico.svg
serve:
	./bin/ara1955 serve
assets:
	python3 tools/make_assets.py
check: test
	./bin/ara1955 grafico /tmp/ara1955-grafico-check.svg
	diff assets/grafico.svg /tmp/ara1955-grafico-check.svg
	./bin/ara1955 demo > /dev/null
	./bin/ara1955 brigade exemplo/brigade.json > /dev/null
clean:
	cargo clean
