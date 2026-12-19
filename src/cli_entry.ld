/* Cluster the common script path to reduce first-touch page faults.
   Only collect executable input sections. The standard link script owns
   segment permissions, relocations, unwinding and all unmatched symbols.
   Match both legacy and v0 Rust symbol names without relying on hashes. */
SECTIONS {
  .kujo.entry : {
    *(.text.main .text.*4kujo4main* .text.*parse_fast_run_cli* .text.*plain_script*)
    *(.text.*9kujo_data4main* .text.*4kujo11data_runner3run* .text.*11data_runner3run*)
    *(.text.*4kujo10run_script* .text.*parse_kujo_program* .text.*read_kujo_source_for_parse*)
    *(.text.*3std2rt* .text.*stack_overflow* .text.*3std3env* .text.*3std3sys4args*)
    *(.text.*7stacker* .text.*__rust_alloc* .text.*__rust_realloc* .text.*__rust_dealloc*)
    *(.text.*3std2fs* .text.*3std3sys2fs* .text.*3std4path* .text.*hashmap_random_keys*)
    *(.text.*3std2io5stdio* .text.*3std2io19default_read_to_end* .text.*LineWriter*)
    *(.text.*4kujo5lexer* .text.*4kujo6parser* .text.*4kujo8compiler*)
    *(.text.*4kujo8bytecode* .text.*4kujo14runtime_limits* .text.*4kujo6module*search_path*)
    *(.text.*4kujo2vm2VM*new_for_script* .text.*4kujo2vm2VM*with_interpreter*)
    *(.text.*4kujo2vm2VM*execute* .text.*4kujo2vm2VM*run_loop* .text.*4kujo2vm2VM*dispatch*)
    *(.text.*4kujo11interpreter11environment* .text.*4kujo11interpreter16native_functions2io*)
    *(.text.*drop_in_place*kujo..ast* .text.*drop_in_place*kujo..bytecode*)
  }
} INSERT BEFORE .text;
