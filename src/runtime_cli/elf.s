# ELF64 ET_EXEC. All references are local differences in one section,
# so extracting .text needs no linker, relocations or page padding.
.text
base:
.ascii "\177ELF"
.byte 2, 1, 1
.zero 9
.short 2, 62
.long 1
.quad 0x400000 + (entry - base)
.quad phdr - base, 0
.long 0
.short 64, 56, 1, 0, 0, 0
phdr:
.long 1, 5                       # PT_LOAD, read + execute
.quad 0, 0x400000, 0x400000
.quad end - base, end - base, 4096
entry:
