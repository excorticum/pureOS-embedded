/* boot.s – entry point x86_64 */
.section .text.boot
.global _start
_start:
    cli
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
    /* Appel kmain avec pointeur manifeste */
    lea rdi, [rip + manifest_region]
    call kmain
    /* Ne doit jamais revenir */
3:
    hlt
    jmp 3b
