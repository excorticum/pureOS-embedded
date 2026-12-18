# pureOS-embedded

**Ultra-lightweight, security-first unikernel browser runtime** written almost entirely in Rust (`no_std` for the critical path).

## Vision

A monocible, capability-based system that eliminates the traditional OS layer between the hardware/firmware and the browser. Designed for maximum isolation, minimal attack surface, deterministic behavior, and sub-50ms cold starts.

**New:** Bootable USB support — create a stick that boots directly into the unikernel + Chromium.

### Core Principles
- Single address space / single process
- Capability model enforced by the Rust type system
- Measured boot + Ed25519 attestation
- Bump allocator (no free, no fragmentation)
- NX by default, W^X strict
- Network filtering before any transmission
- Chromium treated as an untrusted black box

## Quick Start (Development)

```bash
cargo build --release -p kernel --target x86_64-unknown-none
cargo run --release -p vmm
```

## Create a Bootable USB Image

```bash
# Build the kernel first
cargo build --release -p kernel --target x86_64-unknown-none

# Generate the image
chmod +x tools/make-usb.sh
./tools/make-usb.sh pureos-usb.img 512

# Write to USB (WARNING: erases the target device)
sudo dd if=pureos-usb.img of=/dev/sdX bs=4M status=progress oflag=sync
```

See [docs/USB-BOOT.md](docs/USB-BOOT.md) for full instructions and QEMU testing.

## Repository Structure

```
pureOS-embedded/
├─ Cargo.toml
├─ README.md
├─ ARCHITECTURE.md
├─ SECURITY.md
├─ docs/
│   ├─ USB-BOOT.md
│   └─ ROADMAP-USB.md
├─ tools/
│   ├─ make-usb.sh          # USB image builder
│   ├─ verify_attestation.py
│   └─ build_image.py
├─ common/
├─ kernel/
└─ vmm/
```

## Documentation

- [ARCHITECTURE.md](ARCHITECTURE.md) – Detailed design
- [SECURITY.md](SECURITY.md) – Threat model & invariants
- [docs/USB-BOOT.md](docs/USB-BOOT.md) – How to create and use a bootable USB
- [docs/ROADMAP-USB.md](docs/ROADMAP-USB.md) – Path to full Chromium-on-USB experience

## Status

This is a high-quality prototype. The core isolation, capability system, measured boot, VMM scaffolding, and USB image generation are implemented. Real Chromium embedding and graphical output are the next major milestones.

## License

Apache-2.0
