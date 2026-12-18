/* =============================================================================
 * Multiboot2 header for pureOS-embedded
 * =============================================================================
 * This header allows GRUB (and other Multiboot2-compliant bootloaders) to load
 * the kernel correctly. It must be located in the first 32 KiB of the binary
 * and be 64-bit aligned.
 * ========================================================================== */

.section .multiboot2, "a"
.align 8

multiboot2_header_start:
    /* Magic number */
    .long 0xE85250D6

    /* Architecture: 0 = i386 (protected mode / long mode compatible) */
    .long 0

    /* Header length */
    .long multiboot2_header_end - multiboot2_header_start

    /* Checksum */
    .long -(0xE85250D6 + 0 + (multiboot2_header_end - multiboot2_header_start))

    /* ---------- Tags ---------- */

    /* Information request tag (optional but useful) */
    .align 8
info_request_tag:
    .word 1                          /* type = information request */
    .word 0                          /* flags */
    .long info_request_tag_end - info_request_tag
    .long 1                          /* request: command line */
    .long 2                          /* request: boot loader name */
    .long 6                          /* request: memory map */
    .long 8                          /* request: framebuffer info */
info_request_tag_end:

    /* Entry address tag (optional – we rely on ELF entry for now) */
    /* We keep it simple and let the ELF entry point be used. */

    /* Console flags tag – prefer serial + EGA text if available */
    .align 8
console_tag:
    .word 4                          /* type = console flags */
    .word 0
    .long 12
    .long 0x3                        /* require console + EGA text support preferred */

    /* Framebuffer tag request (we will use it later for graphics) */
    .align 8
framebuffer_tag:
    .word 5                          /* type = framebuffer */
    .word 0
    .long 20
    .long 1024                       /* width preference */
    .long 768                        /* height preference */
    .long 32                         /* depth preference */

    /* End tag */
    .align 8
    .word 0                          /* type = end */
    .word 0
    .long 8

multiboot2_header_end:
