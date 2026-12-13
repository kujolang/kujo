/* Untimed GNU libc allocation-request probe for Native Find comparisons. */
#include <stddef.h>
#include <stdio.h>
#include <unistd.h>

/* Call glibc's allocator directly. Resolving via dlsym from an allocator hook
 * can reenter the hook during dynamic-loader initialization. */
extern void *__libc_malloc(size_t);
extern void *__libc_calloc(size_t, size_t);
extern void *__libc_realloc(void *, size_t);

static unsigned long long requests;
static unsigned long long requested_bytes;

static void count(size_t size) {
    __atomic_fetch_add(&requests, 1, __ATOMIC_RELAXED);
    __atomic_fetch_add(&requested_bytes, size, __ATOMIC_RELAXED);
}

void *malloc(size_t size) {
    count(size);
    return __libc_malloc(size);
}

void *calloc(size_t items, size_t size) {
    if (size == 0 || items <= (size_t)-1 / size) {
        count(items * size);
    }
    return __libc_calloc(items, size);
}

void *realloc(void *memory, size_t size) {
    count(size);
    return __libc_realloc(memory, size);
}

__attribute__((destructor)) static void report_allocations(void) {
    char line[80];
    int length = snprintf(line, sizeof(line), "KUJO_FIND_ALLOC %llu %llu\n",
                          __atomic_load_n(&requests, __ATOMIC_RELAXED),
                          __atomic_load_n(&requested_bytes, __ATOMIC_RELAXED));
    if (length <= 0 || (size_t)length >= sizeof(line)) {
        return;
    }
    for (size_t offset = 0; offset < (size_t)length;) {
        ssize_t written = write(STDERR_FILENO, line + offset, (size_t)length - offset);
        if (written <= 0) {
            return;
        }
        offset += (size_t)written;
    }
}
