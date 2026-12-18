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

## How it works

1. The machine firmware (UEFI) detects the USB stick and loads `EFI/BOOT/BOOTX64.EFI` (GRUB).
2. GRUB reads `boot/grub/grub.cfg` and immediately loads `/boot/kernel.elf` via Multiboot2.
3. The unikernel starts, performs measured boot + attestation, initializes the capability broker, and launches Chromium.
4. The user is presented with a full browser session.

## Current Status (Prototype)

- Kernel boots and reaches the spin loop / Chromium launch stub.
- Multiboot2 path is prepared.
- Real Chromium binary embedding and graphical framebuffer are the next steps.

## Troubleshooting

| Symptom | Possible cause | Solution |
|---------|----------------|----------|
| Machine ignores USB | Secure Boot enabled | Disable Secure Boot or sign the bootloader |
| GRUB not found | Incorrect EFI path | Ensure `EFI/BOOT/BOOTX64.EFI` exists |
| Kernel panic | Missing Multiboot2 support | Check kernel entry point |
| Black screen | No framebuffer yet | Use serial console for debugging |

## Next Development Steps

1. Full Multiboot2 header in the kernel
2. UEFI Graphics Output Protocol (GOP) for framebuffer
3. Embedding a real Chromium binary
4. Optional: systemd-boot instead of GRUB for even smaller footprint
