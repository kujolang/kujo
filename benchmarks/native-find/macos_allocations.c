/* Allocation request counters for an untimed macOS benchmark pass.
 * Build with clang -O2 -dynamiclib -o macos_allocations.dylib macos_allocations.c.
 * Includes runtime and dependency calls resolved through these symbols.
 */
#include <stdatomic.h>
#include <stddef.h>
#include <stdio.h>
#include <stdlib.h>

static _Atomic unsigned long long requests;
static _Atomic unsigned long long requested_bytes;

static void count(size_t size) {
    atomic_fetch_add_explicit(&requests, 1, memory_order_relaxed);
    atomic_fetch_add_explicit(&requested_bytes, size, memory_order_relaxed);
}

static void *count_malloc(size_t size) {
    count(size);
    return malloc(size);
}

static void *count_calloc(size_t items, size_t size) {
    if (size == 0 || items <= (size_t)-1 / size) {
        count(items * size);
    }
    return calloc(items, size);
}

static void *count_realloc(void *memory, size_t size) {
    count(size);
    return realloc(memory, size);
}

static int count_aligned(void **memory, size_t alignment, size_t size) {
    count(size);
    return posix_memalign(memory, alignment, size);
}

#define INTERPOSE(replacement, original)                                        \
    __attribute__((used, section("__DATA,__interpose")))                         \
    static const struct {                                                       \
        const void *replacement_pointer;                                        \
        const void *original_pointer;                                           \
    } pair_##original = {(const void *)(replacement), (const void *)(original)}

INTERPOSE(count_malloc, malloc);
INTERPOSE(count_calloc, calloc);
INTERPOSE(count_realloc, realloc);
INTERPOSE(count_aligned, posix_memalign);

__attribute__((destructor)) static void report_allocations(void) {
    fprintf(stderr, "KUJO_FIND_ALLOC %llu %llu\n",
            atomic_load_explicit(&requests, memory_order_relaxed),
            atomic_load_explicit(&requested_bytes, memory_order_relaxed));
}
