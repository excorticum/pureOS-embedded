# Bootable USB Guide – pureOS-embedded

This document explains how to create and use a USB stick that automatically boots the pureOS-embedded unikernel and launches Chromium.

## Quick Start

```bash
# 1. Build the kernel
cargo build --release -p kernel --target x86_64-unknown-none

# 2. Create the USB image
chmod +x tools/make-usb.sh
./tools/make-usb.sh pureos-usb.img 512

# 3. Write to a real USB stick (WARNING: destroys all data on the device)
sudo dd if=pureos-usb.img of=/dev/sdX bs=4M status=progress oflag=sync
```

Replace `/dev/sdX` with the correct device (check with `lsblk`).

## Testing under QEMU (UEFI)

```bash
# Requires OVMF (UEFI firmware)
sudo apt install ovmf          # Debian/Ubuntu
# or
sudo pacman -S edk2-ovmf        # Arch

qemu-system-x86_64 \
  -enable-kvm \
  -m 512 \
  -cpu host \
  -bios /usr/share/OVMF/OVMF_CODE.fd \
  -drive format=raw,file=pureos-usb.img \
  -serial stdio \
  -display gtk
```

## Multiboot2 + Framebuffer

The kernel contains a full Multiboot2 header that requests a framebuffer. When GRUB provides one (via UEFI GOP), the kernel:

1. Parses the framebuffer tag
2. Initializes a linear framebuffer driver
3. Clears the screen to a dark color
4. Draws a simple "BOOT OK" status message

This gives immediate visual confirmation that graphics are working.

See [FRAMEBUFFER.md](FRAMEBUFFER.md) for technical details.

## How it works

1. The machine firmware (UEFI) detects the USB stick and loads `EFI/BOOT/BOOTX64.EFI` (GRUB).
2. GRUB reads `boot/grub/grub.cfg` and loads `/boot/kernel.elf` via Multiboot2, requesting a graphics mode.
3. The unikernel starts, initializes the framebuffer, performs measured boot + attestation, and prepares to launch Chromium.
4. Once Chromium embedding is complete, the user will be presented with a full browser session.

## Current Status (Prototype)

- [x] Multiboot2 header and entry point
- [x] Multiboot2 information parser
- [x] Framebuffer driver (clear, pixels, simple text)
- [x] USB image builder
- [ ] Real Chromium binary embedding
- [ ] Full font + richer graphics
- [ ] Keyboard / mouse input

## Troubleshooting

| Symptom | Possible cause | Solution |
|---------|----------------|----------|
| Machine ignores USB | Secure Boot enabled | Disable Secure Boot or sign the bootloader |
| GRUB not found | Incorrect EFI path | Ensure `EFI/BOOT/BOOTX64.EFI` exists |
| Black screen / no "BOOT OK" | Bootloader did not provide a framebuffer | Force a graphics mode in GRUB or check OVMF |
| Kernel does not start | Multiboot2 header missing / misaligned | Rebuild kernel and regenerate image |
