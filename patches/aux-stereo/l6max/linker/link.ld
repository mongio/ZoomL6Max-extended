ENTRY(aux_stereo_update)
SECTIONS {
  . = PAYLOAD_BASE;
  .text : {
    KEEP(*(.text.patch_hook)) KEEP(*(.text.generated_hook_*))
    KEEP(*(.rodata.l6_patch_info))
    *(.text*) *(.rodata*)
  }
  .aux_stereo_data : { KEEP(*(.data.aux_stereo)) KEEP(*(.data.page)) }
  .patch_hooks : { KEEP(*(.patch_hooks)) }
  .state (NOLOAD) : { *(.data*) *(.bss*) }
  ASSERT(SIZEOF(.state) == 0, "aux-stereo state must be image-backed")
  /DISCARD/ : { *(.ARM.exidx*) *(.ARM.extab*) *(.comment*) }
}
