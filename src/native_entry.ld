/* Claim less common adapters before the broad module selectors. Keep
   them executable with the normal text, outside startup read-ahead. */
SECTIONS {
  .kujo.adapters : {
    *(.text.*4find3cli7execute* .text.*4find3cli6report* .text.*4find3cli18run_canonical_args*)
    *(.text.*3std2fs*10DirBuilder* .text.*6ignore4walk11WalkBuilder5build17h*)
    *(.text.*6ignore3dir6Ignore22add_child_with_entries* .text.*drop_in_place*std..sync..mpsc*)
    *(.text.*7globset14GlobSetBuilder5build17h* .text.*7globset4glob6Tokens15tokens_to_regex*)
    *(.text.*7globset20MultiStrategyBuilder9regex_set* .text.*7globset20MultiStrategyBuilder4edge*)
  }
} INSERT AFTER .text;

/* Keep loader metadata, startup constants and the first instructions
   adjacent in the file. Start executable code on a fresh page so GNU ld
   and LLD can keep the constants and deferred runtime non-executable. */
SECTIONS {
  .kujo.constants : {
    *(.rodata.OPENSSL_cpuid_setup* .rodata.ctype_char_map .rodata.*3std* .rodata.*6lexopt*)
    *(.rodata.*4core* .rodata.*7globset* .rodata.*6memchr* .rodata.*6search4walk*)
    *(.rodata.str1.* .rodata.cst* .rodata..Lanon.* .rodata.*4find* .rodata.*6ignore*)
  }
  .init ALIGN(CONSTANT(MAXPAGESIZE)) : { KEEP(*(.init)) }
  .fini : { KEEP(*(.fini)) }
  .kujo.entry : {
    /* The linked CPU initializer otherwise sits next to decompression code. */
    *(.text.OPENSSL_cpuid_setup .text.ossl_* .text.*___rust_alloc* .text.*___rust_realloc*)
    *(.text .text.main .text.*4main17h* .text.*3std3env* .text.*3std3sys4args*)
    *(.text.*4find3cli21cli_from_process_args* .text.*4find3cli13print_version*)
    *(.text.*3std2io17default_write_fmt*stdio10StdoutLock*)
    *(.text.*4core3fmt5write* .text.*9Formatter3pad* .text.*44_*core..fmt..Display*3fmt*)
    *(.text.*stack_overflow* .text.*3std3sys4sync* .text.*3std4sync4once*)
    /* Avoid pulling in unrelated readers, seek adapters and recursive
       directory iterators on the initial stdout and argument path. */
    *(.text.*3std2io5stdio* .text.*3std2io8buffered9bufwriter* .text.*LineWriter*)
    *(.text.*3std2io5error*5Error4kind* .text.*3std2io19default_read_to_end*)
    *(.text.*3std4path* .text.*3std3sys2fs* .text.*hashmap_random_keys* .text.*__rust_begin_short_backtrace*)
    *(.text.*5alloc7raw_vec* .text.*5alloc4sync* .text.*GenericShunt*)
    *(.text.*vec..into_iter..IntoIter* .text.*4core4iter6traits8iterator8Iterator8try_fold*)
    *(.text.*4find13has_uppercase* .text.*4core3ops8function5FnMut8call_mut*)
    *(.text.*from_ascii_radix* .text.*from_utf8* .text.*PartialEq2eq* .text.*memrchr* .text.*revswap*)
    *(.text.*DoubleEndedIterator* .text.*6lexopt* .text.*lexopt..* .text.*9once_lock*)
    *(.text.*4find3cli* .text.*4find6Filter* .text.*4find9visit_cli* .text.*4find15prepare_ambient*)
    *(.text.*4find8validate* .text.*CliVisitor* .text.*drop_in_place*..find..* .text.*WalkOptions*)
    *(.text.*6search4walk16prepare_walk_for* .text.*6rustix4path* .text.*WalkDiagnostic*)
    *(.text.*6ignore4walk* .text.*6ignore3dir* .text.*drop_in_place*ignore..*)
    /* A short parallel walk enters a scope and samples time even when
       it completes on the caller. Keep peer-only code out of this group. */
    *(.text.*3std3sys3pal4unix4time*8Timespec* .text.*3std4time*7Instant*)
    *(.text.*3std6thread7current* .text.*3std6thread6thread*6Thread3new)
    *(.text.*3std3sys12thread_local5guard3key6enable*)
    /* Keep short byte searches and argument cleanup near the parser. */
    *(.text.*6memchr*memchr2_raw* .text.*6memchr*memchr3_raw*)
    *(.text.*6memchr*6memchr3Two* .text.*6memchr*6memchr5Three*)
    *(.text.*drop_in_place*std..env..ArgsOs* .text.*3ptr42drop_in_place*alloc..string..String*)
    *(.text.*6memchr*memchr_raw* .text.*6memchr*6memchr3One* .text.*std_detect* .text.*xgetbv*)
    *(.text.*3std2fs* .text.*4core3ffi* .text.*4core3str7pattern* .text.*drop_in_place*hashbrown*)
    *(.text.*6ignore9gitignore* .text.*7globset* .text.*globset..* .text.*9hashbrown*)
    /* Ignore parsing and byte searches on directory paths. */
    *(.text.*6ignore19PartialErrorBuilder* .text.*4bstr9ext_slice* .text.*3std3sys3env*)
    *(.text.*6memchr*packedpair* .text.*6memchr6memmem8searcher* .text.*memchr_aligned*)
    *(.text.*4core4iter8adapters11try_process* .text.*iter..adapters..take..Take* .text.*split_once*)
    /* Work stealing and thread lifecycle are needed only when the
       streaming walker promotes a queue to multiple workers. */
    *(.text.*crossbeam_deque* .text.*crossbeam_epoch* .text.*3std3sys12thread_local*)
    *(.text.*3std6thread* .text.*3std3sys6thread* .text.*std..thread..lifecycle*)
    *(.text.*6FnOnce40call_once* .text.*5boxed3BoxD*)
  }
  . = ALIGN(CONSTANT(MAXPAGESIZE));
} INSERT AFTER .rela.plt;
