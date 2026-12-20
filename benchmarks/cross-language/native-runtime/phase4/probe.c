// Each process runs one trace. The timed C region uses runtime inputs.
// Input generation, parsing, process launch and output are timed separately.
#ifdef __APPLE__
#define _DARWIN_C_SOURCE
#else
#define _POSIX_C_SOURCE 200809L
#endif
#include <inttypes.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <time.h>

typedef int64_t Int;

static Int now(void) {
    struct timespec t;
#ifdef __APPLE__
    if (clock_gettime(CLOCK_MONOTONIC_RAW, &t)) abort();
#else
    if (clock_gettime(CLOCK_MONOTONIC, &t)) abort();
#endif
    return t.tv_sec * INT64_C(1000000000) + t.tv_nsec;
}

static Int arg(const char *s, Int max) {
    char *end;
    long n = strtol(s, &end, 10);
    if (*end || n <= 0 || n > max) abort();
    return (Int)n;
}

static Int advance(Int x, Int delta, Int divisor) { return (x * 37 + delta) % divisor; }
static Int calls(Int n, Int x, Int width) {
    for (Int i = 0; i < n; ++i) x = advance(advance(x, i, 99991), width, 65521);
    return x;
}

static Int debit(Int x, Int t) { return x * 23 - t; }
static Int settle(Int x, Int scale) { return (x + 53) % scale; }
static Int balance(Int n, Int x, Int scale) {
    for (Int i = 0; i < n; ++i) x = settle(debit(x, i), scale);
    return x;
}

static Int inventory(const Int *keys, Int n, Int width) {
    Int *bins = malloc((size_t)width * sizeof(*bins));
    if (!bins) abort();
    for (Int i = 0; i < width; ++i) bins[i] = 11;
    Int total = 7;
    for (Int i = 0; i < n; ++i) {
        Int k = keys[i];
        if (k < 0 || k >= width) abort();
        bins[k] -= 2;
        total += bins[k] * (i + 3);
    }
    free(bins);
    return total;
}

int main(int argc, char **argv) {
    if (argc != 6) return 2;
    volatile Int n = arg(argv[2], 1000000);
    volatile Int seed = arg(argv[3], 1000000);
    volatile Int width = arg(argv[4], 1000000);
    Int reps = arg(argv[5], 100);
    Int *data = NULL;
    int nested = !strcmp(argv[1], "nested");
    int emit = !strcmp(argv[1], "keys");
    if (emit || !strcmp(argv[1], "inventory")) {
        data = malloc((size_t)n * sizeof(*data));
        if (!data) abort();
        Int state = seed;
        for (Int i = 0; i < n; ++i) {
            state = state * 16807 % 2147483647;
            data[i] = state % width;
            if (emit) printf("%c%" PRId64, i ? ',' : '[', data[i]);
        }
        if (emit) {
            puts("]");
            free(data);
            return 0;
        }
    } else if (!nested && strcmp(argv[1], "balance")) return 2;
    for (Int i = 0; i < reps; ++i) {
        Int start = now();
        Int result = data ? inventory(data, n, width)
            : nested ? calls(n, seed, width) : balance(n, seed, width);
        Int ns = now() - start;
        printf("%" PRId64 " %" PRId64 " %" PRId64 "\n", i, result, ns);
    }
    free(data);
    return 0;
}
