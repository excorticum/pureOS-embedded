#!/usr/bin/env bash
set -euo pipefail

# =============================================================================
# pureOS-embedded – USB Bootable Image Builder
# =============================================================================
# Creates a bootable disk image that can be written to a USB stick.
# Optionally includes a Chromium binary as a Multiboot2 module.
#
# Usage:
#   ./tools/make-usb.sh [output.img] [size_in_MB] [chromium_binary]
# =============================================================================

OUTPUT="${1:-pureos-usb.img}"
SIZE_MB="${2:-512}"
CHROMIUM_BIN="${3:-}"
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
echo "Output     : ${OUTPUT}"
echo "Size       : ${SIZE_MB} MB"
if [[ -n "${CHROMIUM_BIN}" ]]; then
    echo "Chromium   : ${CHROMIUM_BIN}"
else
    echo "Chromium   : (none – stub mode)"
fi
echo

if [[ ! -f "${KERNEL_PATH}" ]]; then
    echo "[!] Kernel not found at ${KERNEL_PATH}"
    echo "    Run: cargo build --release -p kernel --target x86_64-unknown-none"
    exit 1
fi

if [[ -n "${CHROMIUM_BIN}" && ! -f "${CHROMIUM_BIN}" ]]; then
    echo "[!] Chromium binary not found: ${CHROMIUM_BIN}"
    exit 1
fi

echo "[*] Creating ${SIZE_MB} MB image..."
dd if=/dev/zero of="${OUTPUT}" bs=1M count="${SIZE_MB}" status=progress

echo "[*] Creating GPT + EFI System Partition..."
parted "${OUTPUT}" --script -- \
    mklabel gpt \
    mkpart ESP fat32 1MiB 100% \
    set 1 esp on

LOOP=$(sudo losetup -f --show -P "${OUTPUT}")
echo "[*] Loop device: ${LOOP}"

echo "[*] Formatting FAT32..."
sudo mkfs.vfat -F 32 -n PUREOS "${LOOP}p1"

mkdir -p "${WORKDIR}/esp"
sudo mount "${LOOP}p1" "${WORKDIR}/esp"

echo "[*] Installing boot files..."
sudo mkdir -p "${WORKDIR}/esp/EFI/BOOT"
sudo mkdir -p "${WORKDIR}/esp/boot/grub"

sudo cp "${KERNEL_PATH}" "${WORKDIR}/esp/boot/kernel.elf"

if [[ -n "${CHROMIUM_BIN}" ]]; then
    sudo cp "${CHROMIUM_BIN}" "${WORKDIR}/esp/boot/chromium.bin"
fi

# GRUB configuration
if [[ -n "${CHROMIUM_BIN}" ]]; then
    cat << 'EOF' | sudo tee "${WORKDIR}/esp/boot/grub/grub.cfg" > /dev/null
set timeout=0
set default=0

insmod all_video
insmod gfxterm
insmod fat
insmod part_gpt

menuentry "pureOS-embedded" {
    echo "Loading pureOS-embedded + Chromium..."
    multiboot2 /boot/kernel.elf
    module2 /boot/chromium.bin "chromium"
    boot
}
EOF
else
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
fi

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
fi

cat << 'EOF' | sudo tee "${WORKDIR}/esp/README.txt" > /dev/null
pureOS-embedded – Bootable USB
================================

This USB stick contains a minimal unikernel that boots directly into a
Chromium-based environment.

Writing the image (Linux):
  sudo dd if=pureos-usb.img of=/dev/sdX bs=4M status=progress oflag=sync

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
echo "  qemu-system-x86_64 -enable-kvm -m 512 -bios /usr/share/OVMF/OVMF_CODE.fd -drive format=raw,file=${OUTPUT}"
echo
