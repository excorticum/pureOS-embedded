/* =============================================================================
 * Boot entry point – Multiboot2 compatible
 * =============================================================================
 * On Multiboot2 entry:
 *   EAX = 0x36d76289 (Multiboot2 magic)
 *   EBX = physical address of Multiboot2 information structure
 * ========================================================================== */

.section .text.boot
.global _start

_start:
    /* Disable interrupts immediately */
    cli

    /* Check Multiboot2 magic */
    cmp eax, 0x36d76289
    jne .no_multiboot

    /* Save Multiboot2 info pointer (EBX) for later use by Rust */
    mov [multiboot_info_ptr], ebx

    /* Set up stack */
    lea rsp, [rip + stack_top]

    /* Zero BSS */
    lea rdi, [rip + __bss_start]
    lea rsi, [rip + __bss_end]
1:
    cmp rdi, rsi
    jae 2f
    mov qword ptr [rdi], 0
    add rdi, 8
    jmp 1b
2:
    /* Call Rust entry point */
    /* We pass the Multiboot2 info pointer in RDI (System V ABI) */
    mov rdi, [multiboot_info_ptr]
    call kmain

    /* Should never return */
3:
    hlt
    jmp 3b

.no_multiboot:
    /* Fallback for non-Multiboot2 loaders (QEMU -kernel, etc.) */
    lea rsp, [rip + stack_top]

    /* Zero BSS */
    lea rdi, [rip + __bss_start]
    lea rsi, [rip + __bss_end]
4:
    cmp rdi, rsi
    jae 5f
    mov qword ptr [rdi], 0
    add rdi, 8
    jmp 4b
5:
    /* Call kmain with null pointer (no Multiboot info) */
    xor rdi, rdi
    call kmain

6:
    hlt
    jmp 6b

/* Storage for Multiboot2 information pointer */
.section .data
.align 8
multiboot_info_ptr:
    .quad 0
