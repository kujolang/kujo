/* Deterministic append control for the Linux benchmark interposer. */
#define _GNU_SOURCE
#include <fcntl.h>
#include <stdio.h>
#include <string.h>
#include <unistd.h>

int main(int argc, char **argv) {
    if (argc != 2) return 2;
    int fd = open(argv[1], O_CREAT | O_EXCL | O_RDWR | O_APPEND, 0600);
    if (fd < 0) return 2;
    char buffer[65536];
    if (write(fd, "first\n", 6) != 6 ||
        pread64(fd, buffer, sizeof(buffer), 0) != 6 ||
        memcmp(buffer, "first\n", 6) ||
        write(fd, "second\n", 7) != 7 ||
        pread64(fd, buffer, sizeof(buffer), 6) != 7 ||
        memcmp(buffer, "second\n", 7) ||
        write(fd, "third\n", 6) != 6 ||
        pread64(fd, buffer, sizeof(buffer), 13) != 6 ||
        memcmp(buffer, "third\n", 6) ||
        pread64(fd, buffer, sizeof(buffer), 19) != 0 ||
        close(fd) != 0) {
        return 1;
    }
    return 0;
}
