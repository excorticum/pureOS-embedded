# pureOS-embedded

**Ultra-lightweight, security-first unikernel browser runtime** written almost entirely in Rust (`no_std` for the critical path).

## Vision

A monocible, capability-based system that eliminates the traditional OS layer between the hardware/firmware and the browser. Designed for maximum isolation, minimal attack surface, deterministic behavior, and sub-50ms cold starts.

### Core Principles
- Single address space / single process
- Capability model enforced by the Rust type system
- Measured boot + Ed25519 attestation
- Bump allocator (no free, no fragmentation)
- NX by default, W^X strict
- Network filtering before any transmission
- Chromium treated as an untrusted black box

## Architecture Overview

```
Firmware / QEMU
    ↓
Kernel (Rust no_std)
  ├─ boot.s + rust_entry
  ├─ Identity paging + NX
  ├─ Bump allocator
  ├─ Capability Broker (type-safe)
  ├─ Virtio-net (filtered)
  └─ Measured attestation
    ↓
Single process: Chromium (headless/headful)
```

## Repository Structure

```
pureOS-embedded/
├─ Cargo.toml                 # Workspace
├─ README.md
├─ ARCHITECTURE.md
├─ SECURITY.md
├─ LICENSE
├─ Makefile
├─ .cargo/config.toml
├─ common/                    # Shared types & errors
├─ kernel/                    # Unikernel (no_std)
│   ├─ asm/boot.s
│   ├─ linker.ld
│   └─ src/
├─ vmm/                       # Host mini-VMM (std)
└─ tools/
```

## Quick Start

```bash
# Prerequisites: Rust nightly, QEMU + KVM, zstd

cargo build --release -p kernel
cargo run --release -p vmm
```

## Security Model

See [SECURITY.md](SECURITY.md) for the full threat model, invariants, and attestation design.

## Status

This is a high-quality prototype. The core isolation, capability system, measured boot, and VMM scaffolding are implemented. Chromium integration is stubbed and ready to be replaced by a real sealed binary.

## License

Apache-2.0 (see LICENSE)
