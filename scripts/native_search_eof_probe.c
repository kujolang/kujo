/* Linux-only benchmark interposer. It is never linked into Kujo. */
#define _GNU_SOURCE
#include <dlfcn.h>
#include <errno.h>
#include <liburing.h>
#include <limits.h>
#include <pthread.h>
#include <stdbool.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <unistd.h>

enum { BATCH_LIMIT = 32 };

struct request {
    int fd;
    void *buffer;
    size_t size;
    off64_t offset;
    int result;
    bool complete;
};

static ssize_t (*system_pread)(int, void *, size_t, off64_t);
static pthread_once_t interposer_once = PTHREAD_ONCE_INIT;
static pthread_once_t ring_once = PTHREAD_ONCE_INIT;
static pthread_mutex_t queue_lock = PTHREAD_MUTEX_INITIALIZER;
static pthread_cond_t changed = PTHREAD_COND_INITIALIZER;
static pthread_cond_t work_ready = PTHREAD_COND_INITIALIZER;
static struct request *pending[BATCH_LIMIT];
static unsigned pending_count;
static struct io_uring ring;
static pthread_t worker;
static bool active, batching, running, stopping;
static int setup_error;
static unsigned groups, largest_group, queued_reads, zero_results;
static unsigned submit_calls;
static const char *stats_path;
static _Thread_local int last_fd = -1;
static _Thread_local off64_t next_offset;

static void init_interposer(void) {
    system_pread = dlsym(RTLD_NEXT, "pread64");
    if (!system_pread) _exit(125);
    const char *target = getenv("KUJO_EOF_PROBE_EXE");
    const char *mode = getenv("KUJO_EOF_PROBE_MODE");
    char executable[PATH_MAX];
    ssize_t length = readlink("/proc/self/exe", executable, sizeof(executable) - 1);
    if (!target || !mode || length < 0) return;
    executable[length] = 0;
    active = strcmp(executable, target) == 0;
    batching = strcmp(mode, "batch") == 0;
    if (active) stats_path = getenv("KUJO_EOF_PROBE_STATS");
}

static void process_group(struct request **jobs, unsigned count) {
    for (unsigned i = 0; i < count; i++) {
        struct request *job = jobs[i];
        struct io_uring_sqe *sqe = io_uring_get_sqe(&ring);
        if (!sqe) _exit(125);
        io_uring_prep_read(sqe, job->fd, job->buffer, (unsigned)job->size, job->offset);
        io_uring_sqe_set_data(sqe, job);
    }

    // The caller owns each buffer and descriptor and waits for completion.
    // On a transport failure, fail the benchmark process before any caller
    // can reuse memory that an outstanding request might still reference.
    unsigned submitted = 0;
    while (submitted < count) {
        int result = io_uring_submit(&ring);
        submit_calls++;
        if (result == -EINTR) continue;
        if (result <= 0 || (unsigned)result > count - submitted) _exit(125);
        submitted += (unsigned)result;
    }
    for (unsigned i = 0; i < count; i++) {
        struct io_uring_cqe *event;
        int result;
        do {
            result = io_uring_wait_cqe(&ring, &event);
        } while (result == -EINTR);
        if (result < 0) _exit(125);
        struct request *job = io_uring_cqe_get_data(event);
        job->result = event->res;
        zero_results += event->res == 0;
        io_uring_cqe_seen(&ring, event);
    }
}

static void *drain(void *unused) {
    (void)unused;
    pthread_mutex_lock(&queue_lock);
    while (!stopping) {
        if (!pending_count) {
            pthread_cond_wait(&work_ready, &queue_lock);
            continue;
        }
        unsigned count = pending_count;
        struct request *jobs[BATCH_LIMIT];
        memcpy(jobs, pending, count * sizeof(*pending));
        pending_count = 0;
        pthread_cond_broadcast(&changed);
        pthread_mutex_unlock(&queue_lock);

        process_group(jobs, count);
        groups++;
        queued_reads += count;
        if (count > largest_group) largest_group = count;

        pthread_mutex_lock(&queue_lock);
        for (unsigned i = 0; i < count; i++) jobs[i]->complete = true;
        pthread_cond_broadcast(&changed);
    }
    pthread_mutex_unlock(&queue_lock);
    return NULL;
}

static void init_ring(void) {
    int result = io_uring_queue_init(BATCH_LIMIT, &ring, 0);
    if (result < 0) {
        setup_error = -result;
        return;
    }
    setup_error = pthread_create(&worker, NULL, drain, NULL);
    if (setup_error) {
        io_uring_queue_exit(&ring);
        return;
    }
    running = true;
}

static ssize_t batched_pread(struct request *job) {
    pthread_mutex_lock(&queue_lock);
    while (pending_count == BATCH_LIMIT) {
        pthread_cond_wait(&changed, &queue_lock);
    }
    pending[pending_count++] = job;
    pthread_cond_signal(&work_ready);
    while (!job->complete) {
        pthread_cond_wait(&changed, &queue_lock);
    }
    pthread_mutex_unlock(&queue_lock);
    if (job->result < 0) {
        errno = -job->result;
        return -1;
    }
    return job->result;
}

ssize_t pread64(int fd, void *buffer, size_t size, off64_t offset) {
    pthread_once(&interposer_once, init_interposer);
    if (!active) return system_pread(fd, buffer, size, offset);

    // AutoFileReader asks for 64 KiB at the next offset after processing a
    // short positioned read. Submit that exact request, even on file growth.
    ssize_t result;
    if (batching && size == 65536 && last_fd == fd && next_offset == offset) {
        pthread_once(&ring_once, init_ring);
        if (running) {
            struct request job = { .fd = fd, .buffer = buffer, .size = size, .offset = offset };
            result = batched_pread(&job);
        } else {
            result = system_pread(fd, buffer, size, offset);
        }
    } else {
        result = system_pread(fd, buffer, size, offset);
    }
    if (result > 0 && (size_t)result < size && offset >= 0 && offset <= INT64_MAX - result) {
        last_fd = fd;
        next_offset = offset + result;
    } else {
        last_fd = -1;
    }
    return result;
}

__attribute__((destructor)) static void finish(void) {
    if (running) {
        pthread_mutex_lock(&queue_lock);
        stopping = true;
        pthread_cond_signal(&work_ready);
        pthread_mutex_unlock(&queue_lock);
        pthread_join(worker, NULL);
        io_uring_queue_exit(&ring);
    }
    if (stats_path) {
        FILE *stats = fopen(stats_path, "w");
        if (!stats) _exit(125);
        if (fprintf(stats, "{\"ring_error\":%d,\"groups\":%u,\"largest_group\":%u,"
                    "\"queued_reads\":%u,\"zero_results\":%u,\"submit_calls\":%u}\n",
                    setup_error, groups, largest_group, queued_reads, zero_results, submit_calls) < 0 ||
            fclose(stats) != 0) _exit(125);
    }
}
