#define _GNU_SOURCE
#include <dirent.h>
#include <fcntl.h>
#include <inttypes.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <sys/stat.h>
#include <time.h>
#include <unistd.h>

static uint64_t ns(clockid_t id) {
    struct timespec now;
    if (clock_gettime(id, &now) != 0) exit(2);
    return (uint64_t)now.tv_sec * 1000000000 + now.tv_nsec;
}

int main(int argc, char **argv) {
    if (argc != 4) return 2;
    int relative = atoi(argv[1]), sequential = atoi(argv[2]);
    char parent[1024], path[2048];
    char bytes[65539];
    unsigned files = 0, probes = 0, matches = 0;
    uint64_t wall = ns(CLOCK_MONOTONIC_RAW), cpu = ns(CLOCK_PROCESS_CPUTIME_ID);
    for (unsigned idx = 0; idx < 64; idx++) {
        snprintf(parent, sizeof(parent), "%s/component-%02u", argv[3], idx);
        DIR *dir = opendir(parent);
        if (!dir) return 2;
        struct dirent *entry;
        while ((entry = readdir(dir))) {
            if (entry->d_name[0] == '.') continue;
            int base = dirfd(dir);
            const char *name = entry->d_name;
            if (!relative) {
                snprintf(path, sizeof(path), "%s/%s", parent, name);
                name = path;
                base = AT_FDCWD;
            }
            int fd = openat(base, name, O_CLOEXEC | O_RDONLY | O_NONBLOCK | O_NOCTTY);
            struct stat info;
            if (fd < 0 || fstat(fd, &info) < 0 || !S_ISREG(info.st_mode)) return 2;
            files++;
            ssize_t n = sequential ? read(fd, bytes, sizeof(bytes)) : pread(fd, bytes, sizeof(bytes), 0);
            if (n < 0) return 2;
            if (memmem(bytes, n, "KUJO_SEARCH_NEEDLE", 18)) {
                matches++;
            } else if (n != 0) {
                probes++;
                ssize_t more = sequential ? read(fd, bytes, 65536) : pread(fd, bytes, 65536, n);
                if (more != 0) return 2;
            }
            if (close(fd) < 0) return 2;
        }
        if (closedir(dir) < 0) return 2;
    }
    printf("%u %u %u %" PRIu64 " %" PRIu64 "\n", files, probes, matches,
           ns(CLOCK_MONOTONIC_RAW)-wall, ns(CLOCK_PROCESS_CPUTIME_ID)-cpu);
    return files != 1280 || matches != 32 || probes != 1248;
}
