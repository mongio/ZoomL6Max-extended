ENTRY(pad_per_scena_recall)
SECTIONS {
  . = PAYLOAD_BASE;
  .text : {
    KEEP(*(.text.patch_hook)) KEEP(*(.text.generated_hook_*))
    KEEP(*(.rodata.l6_patch_info))
    *(.text*) *(.rodata*)
  }
  .pad_per_scena_data : { KEEP(*(.data.pad_per_scena)) KEEP(*(.data.page)) }
  .patch_hooks : { KEEP(*(.patch_hooks)) }
  .state (NOLOAD) : { *(.data*) *(.bss*) }
  ASSERT(SIZEOF(.state) == 0, "pad-per-scena state must be image-backed")
  /DISCARD/ : { *(.ARM.exidx*) *(.ARM.extab*) *(.comment*) }
}
