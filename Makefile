.PHONY: build test demo grafico serve assets check clean
build:
	cargo build --release
test:
	cargo test
demo:
	./bin/ara1947 demo
grafico:
	./bin/ara1947 grafico assets/grafico.svg
serve:
	./bin/ara1947 serve
assets:
	python3 tools/make_assets.py
check: test
	./bin/ara1947 grafico /tmp/ara1947-grafico-check.svg
	diff assets/grafico.svg /tmp/ara1947-grafico-check.svg
	./bin/ara1947 demo > /dev/null
	./bin/ara1947 guide exemplo/guide.json > /dev/null
clean:
	cargo clean
