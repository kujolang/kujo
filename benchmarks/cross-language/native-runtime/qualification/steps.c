// Sequential control for the weighted recurrence. Linux campaign only.
#define _POSIX_C_SOURCE 200809L
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <time.h>
#include <inttypes.h>
static uint64_t now(void) {
    struct timespec t;
    if (clock_gettime(CLOCK_MONOTONIC, &t)) abort();
    return (uint64_t)t.tv_sec * 1000000000 + t.tv_nsec;
}
int main(int argc, char **argv) {
    if (argc != 3) return 2;
    volatile uint64_t n = strtoull(argv[1], NULL, 10);
    volatile uint64_t seed = strtoull(argv[2], NULL, 10);
    if (n > 1000000 || seed > 32749) return 2;
    for (int pass=0; pass<16; pass++) {
        uint64_t end=n, x=seed;
        uint64_t start=now();
        for (uint64_t i=2; i<end; i++) x = (x*29+i*7)%32749;
        uint64_t dt=now()-start;
        start=now();
        uint64_t floor=now()-start;
        printf("%d %" PRIu64 " %" PRIu64 " %" PRIu64 "\n",pass,x,dt,floor);
    }
}
