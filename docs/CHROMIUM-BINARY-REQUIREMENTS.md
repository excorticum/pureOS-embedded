# Chromium Binary Requirements for pureOS-embedded

This document describes in detail what a browser binary (Chromium or alternative) must satisfy in order to run correctly on top of the pureOS-embedded unikernel.

---

## 1. High-level contract

The unikernel does **not** provide a traditional POSIX environment.  
There is no libc, no dynamic linker, no `/proc`, no multi-process model, and no system calls in the classic sense.

The browser binary is expected to be a **single, self-contained executable** that:

1. Is loaded as a Multiboot2 module by GRUB.
2. Receives a well-defined hand-off structure from the unikernel.
3. Takes full ownership of the machine after the jump.
4. Renders directly into a linear framebuffer provided by the unikernel.
5. Obtains all privileged resources (network, etc.) exclusively through the capability broker (future work).

---

## 2. Hand-off ABI (stable contract)

### 2.1 Location of the hand-off structure

- Physical address: **`0x10000`**
- Also passed in register **`RDI`** at the moment of the jump (System V AMD64 ABI).

The binary **must** validate the magic number before using any other field.

### 2.2 Structure definition

```c
// C-compatible definition
struct ChromiumHandoff {
    uint64_t magic;          // must be 0x505552454f530001
    uint64_t fb_addr;        // physical address of the linear framebuffer
    uint32_t fb_width;       // width in pixels
    uint32_t fb_height;      // height in pixels
    uint32_t fb_pitch;       // bytes per scanline
    uint8_t  fb_bpp;         // bits per pixel (currently 32)
    uint8_t  _padding[3];
    uint64_t entry_point;    // physical address where the binary was loaded
    uint64_t binary_size;    // size of the binary in bytes
};
```

Magic value: `0x505552454F530001` (`"PUREOS"` + version 1).

### 2.3 Recommended validation sequence

```c
struct ChromiumHandoff *h = (struct ChromiumHandoff *)0x10000;

if (h->magic != 0x505552454F530001) {
    // Invalid hand-off – halt or panic
    for (;;) __asm__ volatile("hlt");
}

// Optional: also accept the pointer from RDI if preferred
```

---

## 3. Memory model

### 3.1 What the unikernel guarantees

- Identity mapping (virtual address == physical address) for:
  - The first 2 MiB (kernel + early data)
  - The entire range of the Multiboot2 module containing the browser binary
- The framebuffer is also identity-mapped (it comes from UEFI GOP via GRUB).
- No other virtual memory is set up.

### 3.2 What the binary must assume

- It runs in **long mode** (64-bit).
- Paging is already enabled.
- It may only access memory that has been mapped by the unikernel (or that it maps itself later).
- There is **no heap provided** by the unikernel. The binary must bring its own allocator or use a bump / arena style allocator on a pre-reserved region.

### 3.3 Recommended memory layout for the browser

| Region                    | Suggested physical range | Notes |
|---------------------------|---------------------------|-------|
| Hand-off structure        | `0x10000`                 | Fixed |
| Browser binary            | wherever GRUB loaded it   | Identity-mapped by unikernel |
| Browser private heap      | e.g. `0x40000000` – …     | Binary must map it itself if needed |
| Framebuffer               | value from hand-off       | Already mapped |

---

## 4. Framebuffer usage

### 4.1 Format

- Currently fixed to **32 bits per pixel**.
- Preferred layout: **XRGB8888** (`0x00RRGGBB`).
- `fb_pitch` may be larger than `fb_width * 4` (alignment).

### 4.2 Rules

- The binary becomes the **sole owner** of the framebuffer after the jump.
- It may write to it freely.
- Double-buffering, vsync, or page flipping are the responsibility of the binary (the unikernel does not provide them).
- The unikernel will not touch the framebuffer again after the jump.

### 4.3 Minimal example (C)

```c
void plot(uint32_t x, uint32_t y, uint32_t color, struct ChromiumHandoff *h) {
    if (x >= h->fb_width || y >= h->fb_height) return;
    uint32_t *fb = (uint32_t *)h->fb_addr;
    fb[y * (h->fb_pitch / 4) + x] = color;
}
```

---

## 5. Execution environment constraints

The binary **must not** rely on:

- A traditional libc (or must be fully statically linked and avoid Linux syscalls)
- `fork`, `exec`, `clone`, or any multi-process model
- Dynamic loading of shared libraries (`.so`)
- `/dev`, `/proc`, `/sys`
- POSIX threads that require a kernel scheduler (a user-space cooperative or pure userspace scheduler is acceptable)
- Signals, timers based on kernel facilities, etc.

Acceptable approaches:

- Fully static binary with a custom minimal runtime
- Use of a lightweight userspace library that replaces the missing OS services
- Single-threaded design (simplest and most aligned with the unikernel philosophy)

---

## 6. Network and other capabilities (future)

All network access will eventually go through the capability broker of pureOS-embedded.  
The browser will **not** be allowed to open raw sockets.

A future version of the hand-off structure will contain capability tokens or a communication channel with the broker. Until then, networking is out of scope for the first working prototype.

---

## 7. Recommended implementation strategies

### Strategy A – Minimal custom browser engine (fastest path to a working demo)

- Write a very small HTML/CSS renderer (or reuse parts of an existing light engine).
- Render directly into the linear framebuffer.
- No JavaScript at first, or a tiny interpreter.
- Ideal for proving the hand-off and the overall architecture.

### Strategy B – Port of an existing light engine

Candidates:

- **Servo** (or a heavily stripped version)
- **Lightpanda** / other headless-focused engines
- **Ultralight**, **Sciter**, or similar embeddable engines (if their licensing and OS assumptions allow it)

These will require significant adaptation to remove OS dependencies.

### Strategy C – Full Chromium (long-term)

Possible but extremely heavy:

- Requires turning Chromium into a single-process, static binary.
- All sandboxing and multi-process features must be disabled or reimplemented inside the binary.
- Massive engineering effort. Only makes sense after the unikernel and hand-off are fully proven.

**Recommendation for pureOS-embedded at this stage:** start with Strategy A or a very aggressively stripped Strategy B.

---

## 8. Build & packaging checklist

- [ ] Binary is 64-bit ELF (or raw binary) that can be loaded by Multiboot2 `module2`
- [ ] Fully static (no external shared libraries)
- [ ] Entry point is the first instruction of the loaded image (or the binary contains its own small trampoline)
- [ ] Validates the hand-off magic
- [ ] Uses only the memory ranges that are known to be mapped
- [ ] Renders at least a solid color or a simple test pattern into the framebuffer as proof of life
- [ ] Size target for the first prototype: ideally < 30–50 MB

---

## 9. Security considerations for the binary

- The binary runs with the highest privilege level available in the unikernel (effectively ring 0 from its point of view after the jump).
- It should be treated as **partially trusted**. The capability broker and measured boot exist to limit the damage it can do.
- Future versions should verify a cryptographic signature of the module before jumping.
- Compile the binary with strong hardening: CFI, stack protection, etc.

---

## 10. Summary – Minimal viable browser binary

A first successful demonstration only needs to:

1. Be loaded as a Multiboot2 module.
2. Read the hand-off structure at `0x10000` / `RDI`.
3. Validate the magic.
4. Write a visible pattern (or the text "HELLO") into the framebuffer.
5. Enter an infinite loop (or a simple event loop).

Everything beyond that (HTML, CSS, networking, input) can be added incrementally.

---

*This document is the authoritative reference for anyone implementing or porting a browser binary to pureOS-embedded.*
