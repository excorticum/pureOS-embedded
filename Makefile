.PHONY: all kernel vmm clean run

all: kernel vmm

kernel:
	cargo build --release -p kernel

vmm:
	cargo build --release -p vmm

run: all
	cargo run --release -p vmm

clean:
	cargo clean
