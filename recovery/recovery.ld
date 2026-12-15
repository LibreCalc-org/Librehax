ENTRY(Reset_Handler)

MEMORY {
    RECOVERY (rwx) : ORIGIN = 0x24000000, LENGTH = 192K
}

SECTIONS {
    .isr_vector ORIGIN(RECOVERY) : {
        KEEP(*(.isr_vector))
    } > RECOVERY

    .text : {
        *(.text*)
        *(.rodata*)
        . = ALIGN(4);
    } > RECOVERY

    .ARM.extab : {
        *(.ARM.extab*)
    } > RECOVERY

    .ARM.exidx : {
        *(.ARM.exidx*)
    } > RECOVERY

    .data : {
        *(.data*)
        *(.sdata*)
        *(.got*)
    } > RECOVERY

    .bss (NOLOAD) : {
        *(.bss*)
        *(.sbss*)
        *(COMMON)
    } > RECOVERY

    /DISCARD/ : {
        *(.comment)
        *(.note*)
        *(.eh_frame*)
    }

    ASSERT(SIZEOF(.data) == 0, "Recovery image must not require .data initialization")
    ASSERT(SIZEOF(.bss) == 0, "Recovery image must not require .bss initialization")
}
