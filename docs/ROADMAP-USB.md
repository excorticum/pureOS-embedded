# Roadmap – Fully Auto-Bootable Chromium USB

## Goal

Insert USB → power on → Chromium is usable in < 10 seconds, with no traditional OS.

## Current State (v0.1)

- [x] Unikernel core (boot, paging, bump allocator, capability broker)
- [x] Measured boot + attestation scaffolding
- [x] USB image builder (`tools/make-usb.sh`)
- [x] GRUB UEFI configuration
- [ ] Full Multiboot2 compliance in kernel
- [ ] Framebuffer (UEFI GOP or virtio-gpu)
- [ ] Real Chromium embedding
- [ ] Input (keyboard / mouse)
- [ ] Network stack usable from Chromium

## Phase 1 – Reliable Boot (1–2 days)

- Add proper Multiboot2 header to the kernel
- Verify boot under QEMU + real hardware
- Serial console output for debugging

## Phase 2 – Graphics (3–5 days)

- UEFI GOP framebuffer driver
- Simple display of a boot splash / status
- Hand-off of the framebuffer to Chromium

## Phase 3 – Chromium Integration (1 week+)

- Build a minimal Chromium (headless first, then headful)
- Embed the binary in the image or load it as a module
- Launch it as the single process of the unikernel
- Wire network capabilities through the broker

## Phase 4 – Polish

- Secure Boot support (optional)
- Persistent storage partition
- Automatic fallback / recovery entry in GRUB
- Size optimization (target < 300 MB total image)

## Design Principles (never compromise)

- Capability-based access control
- Measured boot + attestation
- Minimal trusted computing base
- No traditional multi-user OS
