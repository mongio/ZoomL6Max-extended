ENTRY(sysex_block)
SECTIONS {
  . = PAYLOAD_BASE;
  .text : {
    KEEP(*(.text.patch_hook)) KEEP(*(.text.generated_hook_*))
    KEEP(*(.rodata.l6_patch_info))
    *(.text*) *(.rodata*)
  }
  .sysex_lunghi_data : { KEEP(*(.data.sysex_lunghi)) }
  .patch_hooks : { KEEP(*(.patch_hooks)) }
  .state (NOLOAD) : { *(.data*) *(.bss*) }
  ASSERT(SIZEOF(.state) == 0, "sysex-lunghi state must be image-backed")
  /DISCARD/ : { *(.ARM.exidx*) *(.ARM.extab*) *(.comment*) }
}
