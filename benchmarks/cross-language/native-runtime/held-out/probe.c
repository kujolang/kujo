// Use the same corpus for string, dictionary, log and structured JSON views.
#ifdef __APPLE__
#define _DARWIN_C_SOURCE
#else
#define _POSIX_C_SOURCE 200809L
#endif
#include <inttypes.h>
#include <jansson.h>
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

static Int advance(Int x, Int delta, Int divisor) {
    return (x * 37 + delta) % divisor;
}

static Int calls(Int n, Int seed, Int width) {
    Int x = seed;
    for (Int i = 0; i < n; ++i) x = advance(advance(x, i, 99991), width, 65521);
    return x;
}

static Int buckets(json_t *indices, size_t width) {
    Int *values = calloc(width, sizeof(*values));
    if (!values) abort();
    Int sum = 0;
    size_t i;
    json_t *value;
    json_array_foreach(indices, i, value) {
        size_t key = (size_t)json_integer_value(value);
        if (key >= width) abort();
        values[key]++;
        sum += values[key] * (Int)(key + 1);
    }
    free(values);
    return sum;
}

static Int keyed(json_t *routes, json_t *labels) {
    json_t *counts = json_object();
    size_t i;
    json_t *label;
    json_array_foreach(labels, i, label) {
        if (json_object_set_new(counts, json_string_value(label), json_integer(0))) abort();
    }
    Int sum = 0;
    json_array_foreach(routes, i, label) {
        json_t *value = json_object_get(counts, json_string_value(label));
        if (json_integer_set(value, json_integer_value(value) + 1)) abort();
        sum += json_integer_value(value) * (Int)(i + 1);
    }
    json_decref(counts);
    return sum;
}

static Int matches(json_t *lines) {
    Int sum = 0;
    size_t i;
    json_t *line;
    json_array_foreach(lines, i, line) {
        if (strstr(json_string_value(line), "café/")) sum += (Int)json_string_length(line);
    }
    return sum;
}

static Int logs(json_t *lines) {
    Int sum = 0;
    size_t i;
    json_t *line;
    json_array_foreach(lines, i, line) {
        const char *path = strchr(json_string_value(line), ' ');
        if (!path) abort();
        const char *end = strchr(++path, ' ');
        if (!end) abort();
        char *separator, *tail;
        long status = strtol(end + 1, &separator, 10);
        if (*separator != ' ') abort();
        long bytes = strtol(separator + 1, &tail, 10);
        if (*tail || status < 100 || status > 599 || bytes < 0 || bytes > 32767) abort();
        sum += status * (end - path) + bytes;
    }
    return sum;
}

static Int decode(const char *source) {
    json_t *rows = json_loads(source, 0, NULL);
    if (!json_is_array(rows)) abort();
    Int sum = 0;
    size_t i;
    json_t *row;
    json_array_foreach(rows, i, row) {
        Int status = json_integer_value(json_object_get(row, "status"));
        Int size = json_integer_value(json_object_get(row, "size"));
        Int length = (Int)json_string_length(json_object_get(row, "path"));
        sum += status * length + size;
    }
    json_decref(rows);
    return sum;
}

#define MEASURE(name, expression) do { \
    Int begin = now(); \
    Int result = (expression); \
    Int duration = now() - begin; \
    printf("%s %" PRId64 " %" PRId64 "\n", name, result, duration); \
} while (0)

int main(int argc, char **argv) {
    if (argc != 3) return 2;
    json_t *data = json_load_file(argv[1], 0, NULL);
    json_t *lines, *routes, *indices, *labels;
    const char *source;
    int input_seed;
    if (json_unpack(data, "{s:o,s:o,s:o,s:o,s:s,s:i}", "lines", &lines,
                    "routes", &routes, "indices", &indices, "labels", &labels,
                    "source", &source, "seed", &input_seed)) return 2;
    volatile Int n = (Int)json_array_size(lines) * 6;
    volatile Int seed = input_seed;
    volatile Int width = (Int)json_array_size(labels);
    long passes = strtol(argv[2], NULL, 10);
    if (passes < 1 || passes > 21 || !width || !n) return 2;
    for (long i = 0; i < passes; ++i) {
        MEASURE("nested_calls", calls(n, seed, width));
        MEASURE("bucket_array", buckets(indices, (size_t)width));
        MEASURE("keyed_counts", keyed(routes, labels));
        MEASURE("utf8_scan", matches(lines));
        MEASURE("dynamic_logs", logs(lines));
        MEASURE("json_decode", decode(source));
    }
    json_decref(data);
}
