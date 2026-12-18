.PHONY: build test demo grafico serve assets check clean
build:
	cargo build --release
test:
	cargo test
demo:
	./bin/ara1931 demo
grafico:
	./bin/ara1931 grafico assets/grafico.svg
serve:
	./bin/ara1931 serve
assets:
	python3 tools/make_assets.py
check: test
	./bin/ara1931 grafico /tmp/ara1931-grafico-check.svg
	diff assets/grafico.svg /tmp/ara1931-grafico-check.svg
	./bin/ara1931 demo > /dev/null
	./bin/ara1931 churn exemplo/sorvete.json > /dev/null
clean:
	cargo clean
