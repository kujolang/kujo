// Warm algorithm control for nonnegative x <- (x * m + i) % d.
// Use alongside the unmodified per-step Clang program, never instead of it.
#ifdef _WIN32
#define WIN32_LEAN_AND_MEAN
#include <windows.h>
#else
#define _POSIX_C_SOURCE 200809L
#include <time.h>
#endif
#include <inttypes.h>
#include <stdio.h>
#include <stdlib.h>

typedef uint64_t U;
#ifndef WIDTH
#define WIDTH 64
#endif

static U now(void) {
#ifdef _WIN32
    LARGE_INTEGER t, f;
    if (!QueryPerformanceFrequency(&f) || !QueryPerformanceCounter(&t)) abort();
    return (U)(t.QuadPart / f.QuadPart) * 1000000000
        + (U)((double)(t.QuadPart % f.QuadPart) * 1e9 / (double)f.QuadPart);
#else
    struct timespec t;
    if (clock_gettime(CLOCK_MONOTONIC, &t)) abort();
    return (U)t.tv_sec * 1000000000 + (U)t.tv_nsec;
#endif
}

static U number(const char *s, U min, U max) {
    char *end;
    U n = strtoull(s, &end, 10);
    if (*s < '0' || *s > '9' || *end || n < min || n > max) exit(2);
    return n;
}

static U high(U x, U y) {
#ifdef __SIZEOF_INT128__
    return (U)(((__uint128_t)x * y) >> 64);
#else
    // Split the product when the target lacks a native 128-bit integer.
    U lo = (uint32_t)x, hi = x >> 32, a = (uint32_t)y, b = y >> 32;
    U cross = hi * a + ((lo * a) >> 32);
    return hi * b + (cross >> 32) + (((uint32_t)cross + lo * b) >> 32);
#endif
}

struct Plan { U a, b, c, m, d, reciprocal; };

static struct Plan plan(U n, U seed, U m, U d, U width) {
    // Each coefficient and input is at most INT32_MAX. The two
    // products plus a bias still fit in an unsigned 64-bit word.
    U a = m, b = 1, c = 0;
    for (U w = 1; w < width; w *= 2) {
        c = (a * c + b * w + c) % d;
        b = (a * b + b) % d;
        a = a * a % d;
    }
    U maximum = seed > d - 1 ? seed : d - 1;
    U bound = UINT64_MAX / d;
    if (maximum * m + n - 1 > bound || maximum * a + b * (n - 1) + c > bound)
        exit(2);
    return (struct Plan){a, b, c, m, d, bound + 1};
}

static U apply(const struct Plan *p, U n, U x) {
    U i = 0;
#ifdef MULTILEVEL
    const U widths[] = {16384, 256, 16};
#else
    const U widths[] = {WIDTH};
#endif
    for (size_t level = 0; level < sizeof widths / sizeof widths[0]; level++) {
        const struct Plan *q = p + level;
        U width = widths[level];
        for (; n - i >= width; i += width) {
            U y = q->a * x + q->b * i + q->c;
            x = y - high(y, q->reciprocal) * q->d;
        }
    }

    for (; i < n; ++i) {
        U y = p->m * x + i;
        x = y - high(y, p->reciprocal) * p->d;
    }
    return x;
}

int main(int argc, char **argv) {
    if (argc != 6) return 2;
    U n = number(argv[1], 1, 1000000), seed = number(argv[2], 0, INT32_MAX);
    U samples = number(argv[3], 1, 1000), m = number(argv[4], 0, INT32_MAX);
    U d = number(argv[5], 2, INT32_MAX);
#ifdef MULTILEVEL
    struct Plan p[] = {plan(n, seed, m, d, 16384), plan(n, seed, m, d, 256),
                       plan(n, seed, m, d, 16)};
#else
    struct Plan p[] = {plan(n, seed, m, d, WIDTH)};
#endif

    U expected = seed;
    for (U i = 0; i < n; ++i) expected = (expected * m + i) % d;
    volatile U count = n, initial = seed, observed = 0;
    U batch = 2000000 / n;
#ifdef MULTILEVEL
    // Sub-microsecond kernels can disappear into a coarse process clock.
    if (batch < 2048) batch = 2048;
#endif
    for (U pass = 0; pass < samples; ++pass) {
        U start = now();
        for (U repeat = 0; repeat < batch; ++repeat)
            observed = apply(p, count, initial);
        U elapsed = now() - start;
        if (observed != expected || !elapsed) return 1;
        printf("%" PRIu64 " %" PRIu64 " %" PRIu64 " %" PRIu64 "\n",
               pass, expected, elapsed, batch);
    }
    return 0;
}
