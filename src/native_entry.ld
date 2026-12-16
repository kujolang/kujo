SECTIONS {
  .kujo.entry : {
    *(.text .text.main .text.*4main17h* .text.*3std3env* .text.*3std3sys4args*)
    *(.text.*4core3fmt5write* .text.*9Formatter3pad* .text.*44_*core..fmt..Display*3fmt*)
    *(.text.*stack_overflow* .text.*3std3sys4sync* .text.*3std4sync4once* .text.*3std2io* .text.*LineWriter*)
    *(.text.*3std4path* .text.*3std3sys2fs* .text.*hashmap_random_keys* .text.*__rust_begin_short_backtrace*)
    *(.text.*5alloc7raw_vec* .text.*5alloc4sync* .text.*GenericShunt* .text.*IntoIter*)
    *(.text.*from_ascii_radix* .text.*from_utf8* .text.*PartialEq2eq* .text.*memrchr* .text.*revswap*)
    *(.text.*DoubleEndedIterator* .text.*6lexopt* .text.*lexopt..* .text.*9once_lock*)
    *(.text.*4find3cli* .text.*4find6Filter* .text.*4find9visit_cli* .text.*4find15prepare_ambient*)
    *(.text.*4find8validate* .text.*CliVisitor* .text.*drop_in_place*..find..* .text.*WalkOptions*)
    *(.text.*6ignore4walk* .text.*6ignore3dir* .text.*drop_in_place*ignore..*)
    *(.text.*6ignore9gitignore* .text.*7globset* .text.*globset..* .text.*9hashbrown*)
  }
} INSERT BEFORE .text;
SECTIONS {
  .kujo.constants : {
    *(.rodata.str1.* .rodata.cst* .rodata..Lanon.* .rodata.*4find* .rodata.*6ignore*)
  }
} INSERT BEFORE .gcc_except_table;
