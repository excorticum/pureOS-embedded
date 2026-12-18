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

## Multiboot2 Support

The kernel now contains a full Multiboot2 header. GRUB can load it with:

```grub
multiboot2 /boot/kernel.elf
boot
```

The entry point correctly detects the Multiboot2 magic (`0x36d76289`) and receives the information structure. A minimal parser is available in `kernel/src/multiboot2.rs` and can extract framebuffer information when provided by the bootloader.

## How it works

1. The machine firmware (UEFI) detects the USB stick and loads `EFI/BOOT/BOOTX64.EFI` (GRUB).
2. GRUB reads `boot/grub/grub.cfg` and loads `/boot/kernel.elf` via Multiboot2.
3. The unikernel starts, performs measured boot + attestation, initializes the capability broker, and launches Chromium.
4. The user is presented with a full browser session (once Chromium embedding is complete).

## Current Status (Prototype)

- [x] Multiboot2 header and entry point
- [x] Basic Multiboot2 information parser
- [x] USB image builder
- [ ] Real Chromium binary embedding
- [ ] Full graphical framebuffer hand-off
- [ ] Keyboard / mouse input

## Troubleshooting

| Symptom | Possible cause | Solution |
|---------|----------------|----------|
| Machine ignores USB | Secure Boot enabled | Disable Secure Boot or sign the bootloader |
| GRUB not found | Incorrect EFI path | Ensure `EFI/BOOT/BOOTX64.EFI` exists |
| Kernel does not start | Multiboot2 header missing / misaligned | Rebuild kernel and regenerate image |
| Black screen | No framebuffer yet | Use serial console (`-serial stdio`) for debugging |
