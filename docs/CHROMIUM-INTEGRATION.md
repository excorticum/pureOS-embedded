# Chromium Integration – pureOS-embedded

## Goal

The unikernel exists for one purpose: to run Chromium as securely and with as little overhead as possible. Everything else (capability broker, measured boot, framebuffer, network filtering) exists to support this single application.

## Current Status

| Component                        | Status          |
|----------------------------------|-----------------|
| Multiboot2 module detection      | Implemented     |
| Hand-off structure               | Implemented     |
| Framebuffer hand-off fields      | Implemented     |
| Real Chromium binary embedding   | Not yet         |
| Jump to Chromium entry point     | Stubbed         |
| Network capability wiring        | Design ready    |

## Architecture of the Hand-off

```
GRUB
  │
  │  loads kernel.elf + (optional) chromium module
  ▼
Unikernel
  │
  │  1. Initialize framebuffer from Multiboot2 tag
  │  2. Initialize memory, paging, broker, attestation
  │  3. Locate Chromium Multiboot2 module
  │  4. Build ChromiumHandoff structure
  │  5. Jump to Chromium entry point
  ▼
Chromium (single process)
  │
  ├─ receives framebuffer address / geometry
  ├─ receives capability tokens via broker
  └─ renders directly into the linear framebuffer
```

## ChromiumHandoff structure

```rust
#[repr(C)]
pub struct ChromiumHandoff {
    pub magic: u64,          // 0x505552454f530001
    pub fb_addr: u64,
    pub fb_width: u32,
    pub fb_height: u32,
    pub fb_pitch: u32,
    pub fb_bpp: u8,
    pub entry_point: u64,    // physical address of the binary
    pub binary_size: u64,
}
```

This structure is the contract between the unikernel and Chromium. A future Chromium port would read this structure from a well-known location or from a register.

## How to supply a real Chromium binary (future)

1. Build a minimal Chromium (headless or headful) as a static binary.
2. Place it on the ESP, for example as `/boot/chromium.bin`.
3. Tell GRUB to load it as a Multiboot2 module:

```grub
multiboot2 /boot/kernel.elf
module2 /boot/chromium.bin "chromium"
boot
```

4. The kernel will detect the module, fill the hand-off structure, and (once the jump is implemented) transfer control.

## Design constraints for the Chromium port

- Must be able to run as a single process with no fork/exec of helper processes (or the helpers must be pre-spawned / replaced by in-process equivalents).
- Must accept an externally provided linear framebuffer.
- Network access must go through the capability broker (no raw sockets).
- Ideally compiled with CFI / ShadowCallStack and other hardening flags.

## Next concrete steps

1. Implement identity mapping of the module pages.
2. Replace the halt loop in `chromium::launch` with a real jump.
3. Build or obtain a minimal Chromium binary that understands the hand-off.
4. Update `tools/make-usb.sh` to optionally include the Chromium binary and the corresponding GRUB `module2` line.
