// Linux benchmark launcher. Build with cc -O2 -static.
#define _GNU_SOURCE
#include <errno.h>
#include <fcntl.h>
#include <stdio.h>
#include <string.h>
#include <sys/resource.h>
#include <sys/wait.h>
#include <time.h>
#include <unistd.h>

static int report_error(const char *operation, int error)
{
    fprintf(stderr, "%s: %s\n", operation, strerror(error));
    return 125;
}

static double seconds(struct timeval value)
{
    return (double)value.tv_sec + (double)value.tv_usec / 1e6;
}

int main(int argc, char **argv)
{
    if (argc < 4) {
        fputs("Usage: linux_measure DIRECTORY OUTPUT EXECUTABLE [ARG ...]\n", stderr);
        return 2;
    }

    int output = open(argv[2], O_WRONLY | O_CLOEXEC | O_CREAT | O_TRUNC, 0600);
    if (output == -1)
        return report_error("open benchmark output", errno);
    struct timespec start, end;
    if (clock_gettime(CLOCK_MONOTONIC, &start) != 0)
        return report_error("read benchmark start time", errno);
    // fork gives the search process a new address space. vfork/posix_spawn
    // can carry the original benchmark driver's RSS high-water mark into it.
    pid_t child = fork();
    if (child == -1)
        return report_error("fork benchmark executable", errno);
    if (child == 0) {
        if (chdir(argv[1]) == 0 && dup2(output, STDOUT_FILENO) != -1)
            execv(argv[3], argv + 3);
        static const char message[] = "Could not start the benchmark executable\n";
        ssize_t written = write(STDERR_FILENO, message, sizeof(message) - 1);
        (void)written;
        _exit(125);
    }
    close(output);

    int status;
    struct rusage usage;
    pid_t waited;
    do {
        waited = wait4(child, &status, 0, &usage);
    } while (waited == -1 && errno == EINTR);
    if (waited == -1)
        return report_error("wait for benchmark executable", errno);
    if (clock_gettime(CLOCK_MONOTONIC, &end) != 0)
        return report_error("read benchmark end time", errno);
    if (WIFSIGNALED(status))
        return 128 + WTERMSIG(status);
    if (!WIFEXITED(status))
        return 125;
    if (WEXITSTATUS(status) != 0)
        return WEXITSTATUS(status);

    double elapsed = (double)(end.tv_sec - start.tv_sec)
                     + (double)(end.tv_nsec - start.tv_nsec) / 1e9;
    printf("{\"wall_s\":%.9f,\"cpu_user_s\":%.6f,\"cpu_sys_s\":%.6f,"
           "\"peak_rss_bytes\":%lld,\"major_page_faults\":%ld,"
           "\"fs_input_ops\":%ld,\"fs_output_ops\":%ld,"
           "\"voluntary_context_switches\":%ld,\"involuntary_context_switches\":%ld}\n",
           elapsed, seconds(usage.ru_utime), seconds(usage.ru_stime),
           (long long)usage.ru_maxrss * 1024, usage.ru_majflt,
           usage.ru_inblock, usage.ru_oublock, usage.ru_nvcsw, usage.ru_nivcsw);
    return fflush(stdout) == EOF ? 125 : 0;
}
