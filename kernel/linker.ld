ENTRY(_start)

SECTIONS
{
    . = 0x100000;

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
    . = . + 0x10000;   /* 64 KiB */
    stack_top = .;

    /* Région de manifeste injectée par le VMM */
    . = ALIGN(4096);
    manifest_region = .;
    . = . + 4096;
}
