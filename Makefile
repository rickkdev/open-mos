.PHONY: build test lint fmt sim clean

build:
	cargo build

test:
	cargo test

lint:
	cargo clippy -- -D warnings

fmt:
	cargo fmt -- --check

fmt-fix:
	cargo fmt

sim:
	cargo run -p open-mos-cli -- sim

all: fmt lint build test

clean:
	cargo clean
