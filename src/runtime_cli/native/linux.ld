ENTRY(_start)
PHDRS { image PT_LOAD FILEHDR PHDRS FLAGS(5); }
SECTIONS {
  . = 0x400000 + SIZEOF_HEADERS;
  .text : { *(.text*) *(.rodata*) }
  /DISCARD/ : { *(.comment) *(.note*) *(.llvm_addrsig) }
}
