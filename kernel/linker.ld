ENTRY(_start)

SECTIONS
{
    /* Multiboot2 header must be in the first 32 KiB and 64-bit aligned */
    . = 0x100000;

    .multiboot2 : {
        KEEP(*(.multiboot2))
    }

    .text : {
        *(.text.boot)
        *(.text*)
    }

    .rodata : {
        *(.rodata*)
    }

    .data : {
        *(.data*)
    }

    .bss : {
        __bss_start = .;
        *(.bss*)
        *(COMMON)
        __bss_end = .;
    }

    . = ALIGN(16);
    stack_bottom = .;
    . = . + 0x10000;   /* 64 KiB stack */
    stack_top = .;

    /* Region reserved for a future injected manifest */
    . = ALIGN(4096);
    manifest_region = .;
    . = . + 4096;
}
