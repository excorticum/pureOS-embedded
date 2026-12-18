# Chromium Integration – pureOS-embedded

## Goal

The unikernel exists for one purpose: to run a browser as securely and with as little overhead as possible.

## Current Status

| Component                              | Status      |
|----------------------------------------|-------------|
| Multiboot2 module detection            | Done        |
| Hand-off structure                     | Done        |
| Framebuffer hand-off fields            | Done        |
| Publish hand-off at known address      | Done        |
| Identity-map of the module pages       | Done        |
| Real jump to entry point               | Done        |
| Detailed binary requirements           | Done        |
| Real browser binary                    | Not yet     |
| Network capability wiring              | Design ready|

## Boot Sequence with a Browser Module

```
GRUB
  │  multiboot2 /boot/kernel.elf
  │  module2    /boot/browser.bin "chromium"
  ▼
Unikernel
  1. Initialize framebuffer
  2. Initialize memory + paging
  3. Detect browser module
  4. Build & publish ChromiumHandoff at 0x10000
  5. Identity-map the module range (executable)
  6. jmp to module entry point (RDI = hand-off address)
  ▼
Browser binary
  - Validates magic
  - Takes ownership of the linear framebuffer
  - Runs as the single process of the system
```

## Hand-off ABI (summary)

- Structure placed at physical address **`0x10000`**
- Also passed in **`RDI`**
- Magic: `0x505552454F530001`

Full field list and detailed requirements are documented in:

**[CHROMIUM-BINARY-REQUIREMENTS.md](CHROMIUM-BINARY-REQUIREMENTS.md)**

## How to test the jump path today

You can supply any small binary (even a simple infinite loop that writes to the framebuffer) as a Multiboot2 module.

```grub
multiboot2 /boot/kernel.elf
module2 /boot/test.bin "chromium"
boot
```

## Next steps

1. Implement a minimal proof-of-life binary that validates the hand-off and draws on the framebuffer.
2. Progressively replace it with a real (stripped) browser engine.
3. Wire network capabilities through the broker.

See the detailed requirements document for the exact constraints a production binary must respect.
