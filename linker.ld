ENTRY(boot)

SECTIONS {
    . = 0x80200000;

    .text :{
        *(.text.boot);
        *(.text .text.*);
    }

    .text.trap : ALIGN(8) {
        *(.text.stvec);
    }

    .rodata : ALIGN(4) {
        *(.rodata .rodata.*);
    }

    .data : ALIGN(4) {
        *(.data .data.*);
    }

    .bss : ALIGN(4) {
	PROVIDE(__bss = .);
        *(.bss .bss.* .sbss .sbss.*);
	PROVIDE(__bss_end = .);
    }

    . = ALIGN(4);
    . += 128 * 1024; /* 128KB */
    PROVIDE(__stack_top = .);


    . = ALIGN(4096);
    PROVIDE(__heap_start = .);
    . += 128 * 1024 * 1024; /* 128 MB */
    PROVIDE(__heap_end = .);


    /DISCARD/ : {
	*(.riscv.attributes)
	*(.debug_*)
	*(.comment)
        *(.eh_frame)
    }
}

