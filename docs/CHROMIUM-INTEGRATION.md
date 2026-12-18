# Chromium Integration – pureOS-embedded

## Goal

The unikernel exists for one purpose: to run Chromium as securely and with as little overhead as possible.

## Current Status

| Component                              | Status      |
|----------------------------------------|-------------|
| Multiboot2 module detection            | Done        |
| Hand-off structure                     | Done        |
| Framebuffer hand-off fields            | Done        |
| Publish hand-off at known address      | Done        |
| Identity-map of the module pages       | Done        |
| Real jump to entry point               | Done        |
| Real Chromium binary                   | Not yet     |
| Network capability wiring              | Design ready|

## Boot Sequence with Chromium

```
GRUB
  │  multiboot2 /boot/kernel.elf
  │  module2    /boot/chromium.bin "chromium"
  ▼
Unikernel
  1. Initialize framebuffer
  2. Initialize memory + paging
  3. Detect Chromium module
  4. Build & publish ChromiumHandoff at 0x10000
  5. Identity-map the module range (executable)
  6. jmp to module entry point (RDI = hand-off address)
  ▼
Chromium
  - Reads hand-off structure
  - Takes ownership of the linear framebuffer
  - Runs as the single process of the system
```

## ChromiumHandoff (ABI)

```rust
#[repr(C)]
pub struct ChromiumHandoff {
    pub magic: u64,          // 0x505552454f530001
    pub fb_addr: u64,
    pub fb_width: u32,
    pub fb_height: u32,
    pub fb_pitch: u32,
    pub fb_bpp: u8,
    pub entry_point: u64,
    pub binary_size: u64,
}
```

Location: physical address `0x10000`  
Passed also in `RDI` at the moment of the jump (System V ABI).

## How to test the jump path today

Even without a real Chromium, you can supply any small binary (or even a simple infinite loop) as a Multiboot2 module. The kernel will:

1. Map it executable
2. Jump to its first byte
3. Pass the hand-off address in RDI

```grub
multiboot2 /boot/kernel.elf
module2 /boot/test.bin "chromium"
boot
```

## Next steps for a real Chromium

1. Build a minimal Chromium (or a custom browser engine) that:
   - Expects the hand-off structure at `0x10000` or in `RDI`
   - Can render into a linear framebuffer
   - Does not require a full traditional OS
2. Place the binary on the ESP as `/boot/chromium.bin`
3. Regenerate the USB image with:
   ```bash
   ./tools/make-usb.sh pureos-usb.img 1024 /path/to/chromium.bin
   ```

## Security notes

- The module is mapped executable and writable for simplicity in the prototype.
- A production version should map it read+execute only after any necessary relocations, and should verify a signature before jumping.
