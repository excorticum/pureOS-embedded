# Framebuffer Driver – pureOS-embedded

## Overview

The framebuffer driver consumes the graphics mode information provided by the Multiboot2 information structure. In practice this information almost always originates from the UEFI Graphics Output Protocol (GOP) via GRUB.

This design keeps the kernel simple: we do not talk to UEFI runtime services ourselves. We only use the already-configured linear framebuffer that the bootloader has set up for us.

## Capabilities (current prototype)

- Clear the screen to a solid color
- Plot individual pixels
- Fill rectangles
- Draw a very small set of debug characters (`O`, `K`, `B`, `T`)

## How it is initialized

1. GRUB requests a framebuffer via the Multiboot2 header tag.
2. GRUB (using UEFI GOP) sets a graphics mode and fills the Multiboot2 framebuffer tag.
3. The kernel parses the tag in `multiboot2::find_framebuffer`.
4. `framebuffer::init_from_multiboot` creates a `Framebuffer` instance and clears the screen to a dark color.
5. A small "BOOT OK" message is drawn so that a graphical boot can be confirmed visually.

## Pixel format

The prototype currently assumes 32-bit XRGB8888 (`0x00RRGGBB`). Most modern GOP modes use this layout. Support for other formats can be added later by reading the color info fields of the Multiboot2 tag.

## Future work

- Full font rendering (embed a small PSF or bitmap font)
- Double buffering / page flipping if the hardware supports it
- Hand-off of the framebuffer to Chromium (so Chromium can render directly into the same memory)
- Optional pure UEFI GOP driver if we ever switch the kernel to a native UEFI application
