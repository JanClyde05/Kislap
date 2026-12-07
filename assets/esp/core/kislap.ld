/* Where a sketch is put in Kislap's ESP32: the program and what it only reads in the
   flash, and in the working memory first the stack, then what it changes. The stack is at
   the very bottom so that one that runs out falls off the memory and is noticed. */
ENTRY(_start)

MEMORY {
    ROM (rx) : ORIGIN = 0x42000000, LENGTH = 4M
    RAM (rw) : ORIGIN = 0x3FC00000, LENGTH = 4M
}

SECTIONS {
    .text : {
        KEEP(*(.text.kislap_start))
        *(.text .text.* .gnu.linkonce.t.*)
        *(.iram .iram.* .iram1 .iram1.*)
        . = ALIGN(4);
    } > ROM

    .rodata : {
        *(.rodata .rodata.* .gnu.linkonce.r.*)
        *(.srodata .srodata.*)
        *(.rodata1)
        . = ALIGN(4);
    } > ROM

    .preinit_array : {
        PROVIDE_HIDDEN(__preinit_array_start = .);
        KEEP(*(.preinit_array))
        PROVIDE_HIDDEN(__preinit_array_end = .);
    } > ROM

    .init_array : {
        PROVIDE_HIDDEN(__init_array_start = .);
        KEEP(*(SORT_BY_INIT_PRIORITY(.init_array.*) SORT_BY_INIT_PRIORITY(.ctors.*)))
        KEEP(*(.init_array .ctors))
        PROVIDE_HIDDEN(__init_array_end = .);
    } > ROM

    .fini_array : {
        PROVIDE_HIDDEN(__fini_array_start = .);
        KEEP(*(SORT_BY_INIT_PRIORITY(.fini_array.*) SORT_BY_INIT_PRIORITY(.dtors.*)))
        KEEP(*(.fini_array .dtors))
        PROVIDE_HIDDEN(__fini_array_end = .);
    } > ROM

    .eh_frame_hdr : { *(.eh_frame_hdr) *(.eh_frame_entry .eh_frame_entry.*) } > ROM
    .eh_frame : { KEEP(*(.eh_frame)) *(.eh_frame.*) } > ROM
    .gcc_except_table : { *(.gcc_except_table .gcc_except_table.*) } > ROM

    .stack (NOLOAD) : {
        . += 32K;
        . = ALIGN(16);
        __stack_top = .;
    } > RAM

    .data : {
        *(.data .data.* .gnu.linkonce.d.*)
        . = ALIGN(8);
        PROVIDE(__global_pointer$ = . + 0x800);
        *(.sdata .sdata.* .gnu.linkonce.s.*)
        *(.tdata .tdata.*)
        . = ALIGN(4);
    } > RAM

    .bss (NOLOAD) : {
        *(.sbss .sbss.* .gnu.linkonce.sb.*)
        *(.tbss .tbss.*)
        *(.bss .bss.* .gnu.linkonce.b.*)
        *(COMMON)
        . = ALIGN(16);
    } > RAM

    PROVIDE(_end = .);
    PROVIDE(end = .);

    /DISCARD/ : {
        *(.comment)
        *(.note .note.*)
        *(.riscv.attributes)
    }
}
