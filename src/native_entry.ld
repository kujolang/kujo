SECTIONS {
  .kujo.entry : {
    /* The linked CPU initializer otherwise sits next to decompression code. */
    *(.text.OPENSSL_cpuid_setup .text.ossl_* .text.*___rust_alloc* .text.*___rust_realloc*)
    *(.text .text.main .text.*4main17h* .text.*3std3env* .text.*3std3sys4args*)
    *(.text.*4core3fmt5write* .text.*9Formatter3pad* .text.*44_*core..fmt..Display*3fmt*)
    *(.text.*stack_overflow* .text.*3std3sys4sync* .text.*3std4sync4once* .text.*3std2io* .text.*LineWriter*)
    *(.text.*3std4path* .text.*3std3sys2fs* .text.*hashmap_random_keys* .text.*__rust_begin_short_backtrace*)
    *(.text.*5alloc7raw_vec* .text.*5alloc4sync* .text.*GenericShunt* .text.*IntoIter*)
    *(.text.*from_ascii_radix* .text.*from_utf8* .text.*PartialEq2eq* .text.*memrchr* .text.*revswap*)
    *(.text.*DoubleEndedIterator* .text.*6lexopt* .text.*lexopt..* .text.*9once_lock*)
    *(.text.*4find3cli* .text.*4find6Filter* .text.*4find9visit_cli* .text.*4find15prepare_ambient*)
    *(.text.*4find8validate* .text.*CliVisitor* .text.*drop_in_place*..find..* .text.*WalkOptions*)
    *(.text.*6search4walk16prepare_walk_for* .text.*6rustix4path* .text.*WalkDiagnostic*)
    *(.text.*6ignore4walk* .text.*6ignore3dir* .text.*drop_in_place*ignore..*)
    /* Promoting a directory queue needs the deque, epoch and thread
       lifecycle together, including the erased worker callbacks. */
    *(.text.*crossbeam_deque* .text.*crossbeam_epoch* .text.*3std3sys12thread_local*)
    *(.text.*3std6thread* .text.*3std3sys6thread* .text.*std..thread..lifecycle*)
    *(.text.*6FnOnce40call_once* .text.*5boxed3BoxD*)
    *(.text.*6memchr*memchr_raw* .text.*6memchr*6memchr3One* .text.*std_detect* .text.*xgetbv*)
    *(.text.*3std2fs* .text.*4core3ffi* .text.*4core3str7pattern* .text.*drop_in_place*hashbrown*)
    *(.text.*6ignore9gitignore* .text.*7globset* .text.*globset..* .text.*9hashbrown*)
    /* Ignore parsing and byte searches on directory paths. */
    *(.text.*6ignore19PartialErrorBuilder* .text.*4bstr9ext_slice* .text.*3std3sys3env*)
    *(.text.*6memchr*packedpair* .text.*6memchr6memmem8searcher* .text.*memchr_aligned*)
    *(.text.*4core4iter8adapters11try_process* .text.*iter..adapters..take..Take* .text.*split_once*)
  }
} INSERT BEFORE .text;
SECTIONS {
  .kujo.constants : {
    *(.rodata.OPENSSL_cpuid_setup* .rodata.ctype_char_map .rodata.*3std* .rodata.*6lexopt*)
    *(.rodata.*4core* .rodata.*7globset* .rodata.*6memchr* .rodata.*6search4walk*)
    *(.rodata.str1.* .rodata.cst* .rodata..Lanon.* .rodata.*4find* .rodata.*6ignore*)
  }
} INSERT BEFORE .gcc_except_table;
