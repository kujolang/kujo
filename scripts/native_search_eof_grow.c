/* Append inside the fixture immediately after the scanner's first read. */
#define _GNU_SOURCE
#include <dlfcn.h>
#include <fcntl.h>
#include <limits.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <unistd.h>

ssize_t pread64(int fd, void *buffer, size_t size, off64_t offset) {
    ssize_t (*read_at)(int, void *, size_t, off64_t) = dlsym(RTLD_NEXT, "pread64");
    if (!read_at) _exit(125);
    ssize_t result = read_at(fd, buffer, size, offset);
    if (offset != 0 || result != 3 || memcmp(buffer, "old", 3)) return result;
    const char *root = getenv("KUJO_EOF_GROW_FIXTURE");
    if (!root) return result;
    char link[64], path[PATH_MAX];
    snprintf(link, sizeof(link), "/proc/self/fd/%d", fd);
    ssize_t length = readlink(link, path, sizeof(path) - 1);
    size_t root_length = strlen(root);
    if (length < 0 || (size_t)length <= root_length) return result;
    path[length] = '\0';
    if (memcmp(path, root, root_length) || path[root_length] != '/') return result;
    int write_fd = open(path, O_WRONLY | O_APPEND | O_NOFOLLOW | O_CLOEXEC);
    static const char extra[] = "suffix\nold\n";
    if (write_fd < 0 || write(write_fd, extra, sizeof(extra) - 1) != (ssize_t)(sizeof(extra) - 1)
        || close(write_fd) != 0) _exit(125);
    return result;
}
