#define _GNU_SOURCE
#include <errno.h>
#include <fcntl.h>
#include <inttypes.h>
#include <liburing.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <sys/stat.h>
#include <time.h>
#include <unistd.h>

enum { WINDOW = 65536 };
struct item {
    int fd;
    off_t end;
    char probe;
};
static uint64_t now(clockid_t clock) {
    struct timespec ts;
    if (clock_gettime(clock, &ts) < 0) exit(2);
    return (uint64_t)ts.tv_sec * 1000000000 + ts.tv_nsec;
}

int main(int argc, char **argv) {
    if (argc < 3) return 2;
    unsigned batch = (unsigned)strtoul(argv[1], NULL, 10);
    unsigned count = (unsigned)argc - 2;
    if (batch > 32) return 2;
    struct item *files = calloc(count, sizeof(*files));
    char *buffer = malloc(WINDOW);
    if (!files || !buffer) return 2;
    uint64_t checksum = 0;
    for (unsigned index = 0; index < count; index++) {
        struct stat info;
        struct item *file = &files[index];
        file->fd = open(argv[index + 2], O_RDONLY | O_CLOEXEC);
        if (file->fd < 0 || fstat(file->fd, &info) != 0 || !S_ISREG(info.st_mode)) return 2;
        off_t offset = 0;
        while (offset < info.st_size) {
            size_t request = info.st_size - offset > WINDOW ? WINDOW : (size_t)(info.st_size - offset);
            ssize_t bytes = pread(file->fd, buffer, request, offset);
            if (bytes <= 0) return 2;
            offset += bytes;
            for (size_t i = 0; i < (size_t)bytes; i++) checksum += (unsigned char)buffer[i];
        }
        file->end = offset;
    }
    uint64_t wall_start = now(CLOCK_MONOTONIC);
    uint64_t cpu_start = now(CLOCK_PROCESS_CPUTIME_ID);
    struct io_uring ring;
    if (batch && io_uring_queue_init(batch, &ring, 0) < 0) return 2;
    uint64_t reading_start = now(CLOCK_MONOTONIC);
    unsigned submits = 0;
    for (unsigned index = 0; index < count;) {
        if (!batch) {
            struct item *file = &files[index++];
            if (pread(file->fd, &file->probe, 1, file->end) != 0) return 1;
            continue;
        }
        unsigned width = count - index < batch ? count - index : batch;
        for (unsigned i = 0; i < width; i++) {
            struct item *file = &files[index + i];
            struct io_uring_sqe *sqe = io_uring_get_sqe(&ring);
            if (!sqe) return 2;
            io_uring_prep_read(sqe, file->fd, &file->probe, 1, file->end);
        }
        if (io_uring_submit(&ring) != (int)width) return 2;
        submits++;
        for (unsigned i = 0; i < width; i++) {
            struct io_uring_cqe *event;
            if (io_uring_wait_cqe(&ring, &event) != 0 || event->res != 0) return 1;
            io_uring_cqe_seen(&ring, event);
        }
        index += width;
    }
    uint64_t reading = now(CLOCK_MONOTONIC) - reading_start;
    if (batch) io_uring_queue_exit(&ring);
    uint64_t cpu = now(CLOCK_PROCESS_CPUTIME_ID) - cpu_start;
    uint64_t wall = now(CLOCK_MONOTONIC) - wall_start;
    printf("%" PRIu64 " %" PRIu64 " %" PRIu64 " %" PRIu64 " %u\n",
           checksum, wall, reading, cpu, submits);
    for (unsigned i = 0; i < count; i++) close(files[i].fd);
    free(buffer);
    free(files);
    return 0;
}
