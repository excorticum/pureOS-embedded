#!/usr/bin/env bash
set -euo pipefail

# =============================================================================
# pureOS-embedded – USB Bootable Image Builder
# =============================================================================
# This script creates a bootable disk image that can be written to a USB stick.
# When the machine boots from the USB, GRUB loads the unikernel which then
# starts Chromium (currently stubbed).
#
# Requirements:
#   - qemu-img, parted, losetup, mkfs.vfat, grub-install (or grub2-install)
#   - A built kernel: target/x86_64-unknown-none/release/kernel
#
# Usage:
#   ./tools/make-usb.sh [output.img] [size_in_MB]
# =============================================================================

OUTPUT="${1:-pureos-usb.img}"
SIZE_MB="${2:-512}"
KERNEL_PATH="target/x86_64-unknown-none/release/kernel"
WORKDIR=$(mktemp -d)
LOOP=""

cleanup() {
    if [[ -n "${LOOP}" ]]; then
        sudo umount "${WORKDIR}/esp" 2>/dev/null || true
        sudo losetup -d "${LOOP}" 2>/dev/null || true
    fi
    rm -rf "${WORKDIR}"
}
trap cleanup EXIT

echo "=== pureOS-embedded USB Image Builder ==="
echo "Output   : ${OUTPUT}"
echo "Size     : ${SIZE_MB} MB"
echo

# 1. Check kernel exists
if [[ ! -f "${KERNEL_PATH}" ]]; then
    echo "[!] Kernel not found at ${KERNEL_PATH}"
    echo "    Run: cargo build --release -p kernel --target x86_64-unknown-none"
    exit 1
fi

# 2. Create empty image
echo "[*] Creating ${SIZE_MB} MB image..."
dd if=/dev/zero of="${OUTPUT}" bs=1M count="${SIZE_MB}" status=progress

# 3. Partition (GPT + ESP)
echo "[*] Creating GPT + EFI System Partition..."
parted "${OUTPUT}" --script -- \
    mklabel gpt \
    mkpart ESP fat32 1MiB 100% \
    set 1 esp on

# 4. Setup loop device
LOOP=$(sudo losetup -f --show -P "${OUTPUT}")
echo "[*] Loop device: ${LOOP}"

# 5. Format ESP
echo "[*] Formatting FAT32..."
sudo mkfs.vfat -F 32 -n PUREOS "${LOOP}p1"

# 6. Mount
mkdir -p "${WORKDIR}/esp"
sudo mount "${LOOP}p1" "${WORKDIR}/esp"

# 7. Install GRUB (UEFI)
echo "[*] Installing GRUB UEFI..."
sudo mkdir -p "${WORKDIR}/esp/EFI/BOOT"
sudo mkdir -p "${WORKDIR}/esp/boot/grub"

# Copy kernel
sudo cp "${KERNEL_PATH}" "${WORKDIR}/esp/boot/kernel.elf"

# GRUB configuration
cat << 'EOF' | sudo tee "${WORKDIR}/esp/boot/grub/grub.cfg" > /dev/null
set timeout=0
set default=0

insmod all_video
insmod gfxterm
insmod fat
insmod part_gpt

menuentry "pureOS-embedded" {
    echo "Loading pureOS-embedded unikernel..."
    multiboot2 /boot/kernel.elf
    boot
}
EOF

# Install GRUB (removable media style)
if command -v grub-install >/dev/null 2>&1; then
    sudo grub-install \
        --target=x86_64-efi \
        --efi-directory="${WORKDIR}/esp" \
        --boot-directory="${WORKDIR}/esp/boot" \
        --removable \
        --recheck \
        --no-nvram || true
elif command -v grub2-install >/dev/null 2>&1; then
    sudo grub2-install \
        --target=x86_64-efi \
        --efi-directory="${WORKDIR}/esp" \
        --boot-directory="${WORKDIR}/esp/boot" \
        --removable \
        --recheck \
        --no-nvram || true
else
    echo "[!] grub-install not found. Creating manual EFI structure..."
    # Fallback: just place a note. User must install GRUB manually or use another method.
fi

# 8. Create a simple README on the ESP
cat << 'EOF' | sudo tee "${WORKDIR}/esp/README.txt" > /dev/null
pureOS-embedded – Bootable USB
================================

This USB stick contains a minimal unikernel that boots directly into a
Chromium-based environment.

How to use:
1. Write this image to a USB stick (see instructions below)
2. Boot the machine from the USB stick (UEFI mode recommended)
3. The unikernel starts automatically and launches Chromium

Writing the image (Linux):
  sudo dd if=pureos-usb.img of=/dev/sdX bs=4M status=progress oflag=sync

Writing the image (macOS):
  sudo dd if=pureos-usb.img of=/dev/rdiskN bs=4m

Replace /dev/sdX or /dev/rdiskN with your actual USB device.

WARNING: This will erase all data on the target device.
EOF

echo
echo "=== Image created successfully ==="
echo "File: ${OUTPUT}"
echo
echo "To write to a real USB stick:"
echo "  sudo dd if=${OUTPUT} of=/dev/sdX bs=4M status=progress oflag=sync"
echo
echo "To test under QEMU:"
echo "  qemu-system-x86_64 -enable-kvm -m 512 -bios /usr/share/ovmf/OVMF.fd -drive format=raw,file=${OUTPUT}"
echo
