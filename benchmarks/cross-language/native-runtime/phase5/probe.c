// Same inputs and arithmetic as probe.kujo. Generate immutable inputs
// outside timing. Volatile arguments keep repeated calls observable.
#ifndef _WIN32
#define _POSIX_C_SOURCE 200809L
#else
#define WIN32_LEAN_AND_MEAN
#include <windows.h>
#endif
#include <inttypes.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <time.h>

typedef int64_t Int;
static Int now(void) {
#ifdef _WIN32
    LARGE_INTEGER f, t;
    if (!QueryPerformanceFrequency(&f) || !QueryPerformanceCounter(&t)) abort();
    return (t.QuadPart / f.QuadPart) * INT64_C(1000000000)
         + (Int)((double)(t.QuadPart % f.QuadPart) * 1e9 / (double)f.QuadPart);
#else
    struct timespec t;
    if (clock_gettime(CLOCK_MONOTONIC, &t)) abort();
    return t.tv_sec * INT64_C(1000000000) + t.tv_nsec;
#endif
}

static Int positive(const char *s, Int max) {
    char *end;
    long v = strtol(s, &end, 10);
    if (v < 1 || v > max || *end) abort();
    return v;
}
static Int fib(Int n) {
    if (n < 2) return n;
    return fib(n-1) + fib(n-2);
}
static Int lucas(Int n) {
    if (n == 0) return 2;
    if (n == 1) return 1;
    return lucas(n-2) + lucas(n-1);
}
static Int tree(Int n, Int seed) {
    if (n < 1) return seed;
    return tree(n-1, seed+1) + tree(n-1, seed+2);
}
static Int eight(Int n, Int seed) {
    Int a[] = {seed,1,2,3,4,5,6,7}, sum = 0;
    for (Int i = 0; i < n; ++i) {
        Int k = i % 8;
        a[k] = (a[k] + i) % 65521;
        sum += a[k];
    }
    return sum;
}
static Int seven(Int n, Int seed) {
    Int a[] = {seed,3,5,7,9,11,13}, sum = 0;
    for (Int i = 0; i < n; ++i) {
        Int k = (i * 5) % 7;
        a[k] = (a[k] * 3 + i) % 65521;
        sum += a[k] + a[6-k];
    }
    return sum;
}
static Int scatter(const Int *keys, Int n, Int width) {
    Int *counts = malloc(sizeof(*counts) * (size_t)width);
    if (!counts) abort();
    for (Int i = 0; i < width; ++i) counts[i] = 3;
    Int sum = 0;
    for (Int i = 0; i < n; ++i) {
        Int k = keys[i];
        if (k < 0 || k >= width) abort();
        counts[k] += 2;
        sum += counts[k] * (k + 1);
    }
    free(counts);
    return sum;
}
static Int step(Int x, Int i) { return (x * 13 + i) % 65521; }
static Int calls(Int n, Int x) {
    for (Int i = 0; i < n; ++i) x = step(x, i);
    return x;
}
static Int arithmetic(Int n, Int x) {
    for (Int i = 0; i < n; ++i) x = (x * 31 + i) % 1000003;
    return x;
}
typedef char Row[48];
static Int invoice(const Row *rows, Int n) {
    Int sum = 0;
    for (Int i = 0; i < n; ++i) {
        const char *field = strchr(rows[i], ',');
        if (!field) abort();
        char *end;
        Int qty = strtol(field + 1, &end, 10);
        if (*end != ',') abort();
        Int price = strtol(end + 1, &end, 10);
        if (*end) abort();
        sum += qty * price;
    }
    return sum;
}

int main(int argc, char **argv) {
    if (argc != 5) return 2;
    const char *names[] = {"fib","lucas","tree","eight","seven","scatter","calls","arithmetic","invoice"};
    int kind = 0;
    while (kind < 9 && strcmp(argv[1], names[kind])) ++kind;
    if (kind == 9) return 2;
    volatile Int n = positive(argv[2], kind < 3 ? 30 : 1000000);
    volatile Int seed = positive(argv[3], 65521);
    Int reps = positive(argv[4], 1000);
    Int *keys = NULL;
    Row *rows = NULL;
    if (kind == 5) {
        keys = malloc((size_t)n * sizeof(*keys));
        if (!keys) abort();
        Int state = 31;
        for (Int i = 0; i < n; ++i) {
            state = state * 16807 % 2147483647;
            keys[i] = state % seed;
        }
    }
    if (kind == 8) {
        rows = malloc((size_t)n * sizeof(*rows));
        if (!rows) abort();
        for (Int i = 0; i < n; ++i)
            snprintf(rows[i], sizeof(Row), "sku%" PRId64 ",%" PRId64 ",%" PRId64,
                     i, i % 17 + 1, (i * seed) % 10103 + 1);
    }
    for (Int pass = 0; pass < reps; ++pass) {
        Int start = now(), sum;
        switch (kind) {
            case 0: sum = fib(n); break;
            case 1: sum = lucas(n); break;
            case 2: sum = tree(n,seed); break;
            case 3: sum = eight(n,seed); break;
            case 4: sum = seven(n,seed); break;
            case 5: sum = scatter(keys,n,seed); break;
            case 6: sum = calls(n,seed); break;
            case 7: sum = arithmetic(n,seed); break;
            default: sum = invoice(rows,n);
        }
        printf("%" PRId64 " %" PRId64 " %" PRId64 "\n", pass, sum, now()-start);
    }
    free(rows);
    free(keys);
    return 0;
}
