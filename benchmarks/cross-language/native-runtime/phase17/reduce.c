#include <inttypes.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
int main(int argc, char **argv) {
    if (argc != 3) return 2;
    int64_t n = strtoll(argv[1], NULL, 10), x = strtoll(argv[2], NULL, 10);
    if (n < 0 || n > 50000000 || x < 0 || x >= 999983) return 2;
    for (int64_t i = 0; i < n; i++) x = (x * 37 + i * 5) % 999983;
    printf("%" PRId64 "\n", x);
    return 0;
}
