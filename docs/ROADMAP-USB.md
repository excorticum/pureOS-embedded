# Roadmap – Fully Auto-Bootable Chromium USB

## Goal

Insert USB → power on → Chromium is usable in < 10 seconds, with no traditional OS.

## Current State

- [x] Unikernel core (boot, paging, bump allocator, capability broker)
- [x] Measured boot + attestation scaffolding
- [x] USB image builder (`tools/make-usb.sh`)
- [x] GRUB UEFI configuration
- [x] Full Multiboot2 compliance
- [x] Framebuffer driver (Multiboot2 / GOP via GRUB)
- [x] Chromium module detection + hand-off structure
- [ ] Identity-map of Chromium module + real jump
- [ ] Real Chromium binary (minimal build)
- [ ] Input (keyboard / mouse)
- [ ] Network stack usable from Chromium via capabilities

## Phase 1 – Reliable Boot + Graphics (done)

- Multiboot2 header
- Framebuffer from Multiboot2 tag
- Visual "BOOT OK" confirmation

## Phase 2 – Chromium Hand-off (in progress)

- [x] Module detection
- [x] Hand-off structure
- [ ] Map module pages
- [ ] Jump to entry point
- [ ] Minimal Chromium that accepts the hand-off

## Phase 3 – Full Experience

- Keyboard / mouse (virtio-input or UEFI SimpleInput leftovers)
- Network filtering enforced by the broker
- Persistent storage partition (optional)
- Secure Boot support

## Design Principles (never compromise)

- Capability-based access control
- Measured boot + attestation
- Minimal trusted computing base
- No traditional multi-user OS
