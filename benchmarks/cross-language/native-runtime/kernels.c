// POSIX C reference. Inputs are bounded to the lab profiles.
#ifdef __APPLE__
#define _DARWIN_C_SOURCE
#else
#define _POSIX_C_SOURCE 200809L
#endif
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <time.h>

typedef int64_t Int;
static const char *records[] = {
    "GET /index 200", "GET /search 404", "POST /login 200", "PUT /item 403"
};

static Int arithmetic(Int n, Int seed) {
    Int x = seed;
    for (Int i = 0; i < n; ++i) x = (x * 31 + i) % 1000003;
    return x;
}

static Int fib(Int n) {
    if (n < 2) return n;
    return fib(n - 1) + fib(n - 2);
}

static Int step(Int x, Int i) { return (x * 13 + i) % 65521; }

static Int calls(Int n, Int seed) {
    Int x = seed;
    for (Int i = 0; i < n; ++i) x = step(x, i);
    return x;
}

static Int arrays(Int n, Int seed) {
    Int values[] = {seed, 1, 2, 3, 4, 5, 6, 7}, total = 0;
    for (Int i = 0; i < n; ++i) {
        Int j = i % 8;
        values[j] = (values[j] + i) % 65521;
        total += values[j];
    }
    return total;
}

// Open addressing for the two fixed, tiny string-keyed tables.
typedef struct { const char *key; Int value; } Entry;
static Int *slot(Entry table[8], const char *key) {
    unsigned hash = 0;
    for (const char *p = key; *p; ++p) hash = hash * 31 + (unsigned char)*p;
    for (int probe = 0; probe < 8; ++probe) {
        Entry *item = &table[(hash + probe) % 8];
        if (!item->key) item->key = key;
        if (!strcmp(item->key, key)) return &item->value;
    }
    abort();
}

static Int dictionaries(Int n, Int seed) {
    const char *keys[] = {"red", "green", "blue", "white"};
    Entry table[8] = {0};
    for (int i = 0; i < 4; ++i) *slot(table, keys[i]) = i ? i : seed;
    Int total = 0;
    for (Int i = 0; i < n; ++i) {
        Int *value = slot(table, keys[i % 4]);
        *value = (*value + i) % 65521;
        total += *value;
    }
    return total;
}

static Int strings(Int n, Int seed) {
    Int total = seed;
    for (Int i = 0; i < n; ++i) {
        const char *s = records[(i + seed) % 4];
        total += (Int)strlen(s) + (strstr(s, "200") != NULL);
    }
    return total;
}

static Int json_encode(Int n, Int seed) {
    char row[96];
    Int total = seed;
    for (Int i = 0; i < n; ++i) {
        int length = snprintf(row, sizeof row, "[%lld,%lld,%lld]",
                              (long long)i, (long long)seed, (long long)total);
        if (length < 0 || (size_t)length >= sizeof row) abort();
        total += length;
    }
    return total;
}

static Int log_report(Int n, Int seed) {
    Entry totals[8] = {0};
    *slot(totals, "200") = seed;
    *slot(totals, "404") = 0;
    *slot(totals, "403") = 0;
    for (Int i = 0; i < n; ++i) {
        const char *path = strchr(records[i % 4], ' ') + 1;
        const char *end = strchr(path, ' ');
        *slot(totals, end + 1) += end - path;
    }
    return *slot(totals, "200") * 7 + *slot(totals, "404") * 3 + *slot(totals, "403");
}

static Int now(void) {
    struct timespec t;
#ifdef __APPLE__
    if (clock_gettime(CLOCK_MONOTONIC_RAW, &t)) abort();
#else
    if (clock_gettime(CLOCK_MONOTONIC, &t)) abort();
#endif
    return t.tv_sec * INT64_C(1000000000) + t.tv_nsec;
}

#define MEASURE(name, expression) do { \
    Int begin = now(); \
    Int result = (expression); \
    Int elapsed = now() - begin; \
    printf("%s %lld %lld\n", name, (long long)result, (long long)elapsed); \
} while (0)

int main(int argc, char **argv) {
    if (argc != 6) return 2;
    int passes = atoi(argv[1]);
    volatile Int n = atoi(argv[2]), depth = atoi(argv[3]);
    volatile Int seed = atoi(argv[4]), count = atoi(argv[5]);
    if (passes < 1 || passes > 101 || n < 1 || n > 1000000 || depth < 1 ||
        depth > 25 || seed != 17 || count < 1 || count > 100000) return 2;
    for (int i = 0; i < passes; ++i) {
        MEASURE("arithmetic", arithmetic(n, seed));
        MEASURE("recursion", fib(depth));
        MEASURE("calls", calls(count, seed));
        MEASURE("arrays", arrays(count, seed));
        MEASURE("dictionaries", dictionaries(count, seed));
        MEASURE("strings", strings(count, seed));
        MEASURE("json", json_encode(count, seed));
        MEASURE("log_report", log_report(count, seed));
    }
}
