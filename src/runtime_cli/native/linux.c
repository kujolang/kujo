// Freestanding Linux x86-64 primitives. No system headers or startup objects.
// Only reachable operations survive optimization and section collection.
typedef long Int;
typedef _Bool Bool;
typedef struct {
    const char *data;
    Int size;
} Text;
#define INLINE static inline __attribute__((always_inline))

INLINE Int call6(Int nr, Int a, Int b, Int c, Int d, Int e, Int f) {
    register Int r10 __asm__("r10") = d;
    register Int r8 __asm__("r8") = e;
    register Int r9 __asm__("r9") = f;
    __asm__ volatile("syscall"
                     : "+a"(nr)
                     : "D"(a), "S"(b), "d"(c), "r"(r10), "r"(r8), "r"(r9)
                     : "rcx", "r11", "memory");
    return nr;
}
INLINE Int call3(Int nr, Int a, Int b, Int c) {
    __asm__ volatile("syscall" : "+a"(nr) : "D"(a), "S"(b), "d"(c) : "rcx", "r11", "memory");
    return nr;
}
static __attribute__((noreturn)) void finish(Int code) {
    call3(60, code, 0, 0);
    __builtin_unreachable();
}

// Clang can lower aggregate copies to these even with -ffreestanding.
void *memcpy(void *dst, const void *src, unsigned long n) {
    for (unsigned long i = 0; i < n; i++)
        ((char *)dst)[i] = ((const char *)src)[i];
    return dst;
}
void *memset(void *dst, int c, unsigned long n) {
    for (unsigned long i = 0; i < n; i++)
        ((char *)dst)[i] = c;
    return dst;
}
INLINE Bool equal(Text a, Text b) {
    if (a.size != b.size)
        return 0;
    for (Int i = 0; i < a.size; i++)
        if (a.data[i] != b.data[i])
            return 0;
    return 1;
}
static Int length(Text s) {
    Int n = 0;
    for (Int i = 0; i < s.size; i++)
        n += (s.data[i] & 192) != 128;
    return n;
}
static Text read_input(char *buf, Int limit) {
    Int n = 0;
    for (;;) {
        Int r = call3(0, 0, (Int)(buf + n), limit + 1 - n);
        if (r < 0 || n + r > limit)
            finish(4);
        if (!r)
            break;
        n += r;
    }
    // Reject overlong encodings, truncated scalars, surrogates and > U+10FFFF.
    for (Int i = 0; i < n;) {
        unsigned char c = buf[i++];
        if (c < 128)
            continue;
        if (c < 194 || c > 244 || i == n)
            finish(4);
        unsigned char d = buf[i];
        if ((c == 224 && d < 160) || (c == 237 && d >= 160) || (c == 240 && d < 144) ||
            (c == 244 && d >= 144))
            finish(4);
        for (int j = 1 + (c >= 224) + (c >= 240); j; j--)
            if (i == n || (buf[i++] & 192) != 128)
                finish(4);
    }
    return (Text){buf, n};
}
static void output(Text s) {
    while (s.size) {
        Int n = call3(1, 1, (Int)s.data, s.size);
        if (n <= 0)
            finish(4);
        s.data += n;
        s.size -= n;
    }
}
#define LIT(s) ((Text){s, sizeof(s) - 1})
static void print_text(Text s) {
    output(s);
    output(LIT("\n"));
}
static void print_int(Int x) {
    char buf[21], *p = buf + sizeof(buf);
    unsigned long n = x < 0 ? 0UL - (unsigned long)x : (unsigned long)x;
    do {
        *--p = '0' + n % 10;
        n /= 10;
    } while (n);
    if (x < 0)
        *--p = '-';
    print_text((Text){p, buf + sizeof(buf) - p});
}
static void print_bool(Bool b) { print_text(b ? LIT("true") : LIT("false")); }

typedef struct {
    Int fd;
    Text method, path;
} Request;
typedef struct {
    Int status;
    Text body;
} Response;
typedef Response (*Handler)(Request);
typedef struct {
    Text method, path;
    Handler callback;
} Route;
typedef struct {
    Int port, count;
    Route routes[8];
} Server;
INLINE Server make_server(Int port) {
    if (port < 1 || port > 65535)
        finish(4);
    return (Server){.port = port};
}
INLINE Server add_route(Server s, Text method, Text path, Handler callback) {
    if (s.count == 8)
        finish(4);
    s.routes[s.count++] = (Route){method, path, callback};
    return s;
}
INLINE Int route_count(Server s) { return s.count; }
INLINE Bool matches_route(Server s, Int i, Request r) {
    return equal(s.routes[i].method, r.method) && equal(s.routes[i].path, r.path);
}
INLINE Response invoke_route(Server s, Int i, Request r) { return s.routes[i].callback(r); }
INLINE Int open_listener(Server s) {
    Int fd = call3(41, 2, 1, 0); // socket(AF_INET, SOCK_STREAM)
    int on = 1;
    if (fd < 0)
        finish(1);
    call6(54, fd, 1, 2, (Int)&on, 4, 0); // SO_REUSEADDR
    struct {
        unsigned short family, port;
        unsigned ip;
        Int pad;
    } addr = {2, __builtin_bswap16(s.port), 0x0100007f, 0};
    if (call3(49, fd, (Int)&addr, 16) < 0 || call3(50, fd, 32, 0) < 0)
        finish(1);
    return fd;
}
static void close_fd(Int fd) { call3(3, fd, 0, 0); }
static Request receive(Int listener, char *buf) {
    for (;;) {
        Int fd = call3(43, listener, 0, 0);
        if (fd < 0)
            finish(1);
        Int used = 0;
        unsigned window = 0;
        while (used < 8192) {
            struct {
                int fd;
                short events, ready;
            } pollfd = {fd, 1, 0};
            if (call3(7, (Int)&pollfd, 1, 2000) <= 0)
                break;
            Int n = call3(0, fd, (Int)(buf + used), 8192 - used);
            if (n <= 0)
                break;
            Int end = used + n;
            for (; used < end; used++) {
                window = (window << 8) | (unsigned char)buf[used];
                if (window != 0x0d0a0d0a)
                    continue;
                Int m = 0;
                while (m < used && buf[m] != ' ')
                    m++;
                Int p = m + 1;
                while (p < used && buf[p] != ' ' && buf[p] != '?')
                    p++;
                if (!m || p >= used || p == m + 1)
                    goto invalid;
                return (Request){fd, {buf, m}, {buf + m + 1, p - m - 1}};
            }
        }
    invalid:
        close_fd(fd);
    }
}
static __attribute__((noinline)) Bool send_text(Int fd, Text s) {
    while (s.size) {
        Int n = call6(44, fd, (Int)s.data, s.size, 0x4000, 0, 0); // MSG_NOSIGNAL
        if (n <= 0)
            return 0;
        s.data += n;
        s.size -= n;
    }
    return 1;
}
INLINE void respond(Request req, Response response) {
    // HTTP/1.0 close-delimited bodies.
    Text head = response.status == 200 ? LIT("HTTP/1.0 200 OK\r\n\r\n")
                                       : LIT("HTTP/1.0 404 Not Found\r\n\r\n");
    if (send_text(req.fd, head))
        send_text(req.fd, response.body);
    close_fd(req.fd);
}

#define CHECKED(name, op)                                                                          \
    INLINE Int name(Int a, Int b) {                                                                \
        Int result;                                                                                \
        if (op(a, b, &result))                                                                     \
            finish(4);                                                                             \
        return result;                                                                             \
    }
CHECKED(add, __builtin_add_overflow)
CHECKED(sub, __builtin_sub_overflow)
CHECKED(mul, __builtin_mul_overflow)
