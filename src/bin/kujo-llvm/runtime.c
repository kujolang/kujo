// Private support for the closed, single-threaded LLVM subset. All references
// originate here. Array operands are borrowed unless marked as consumed.
#include <inttypes.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <time.h>
typedef int64_t I;
_Static_assert(sizeof(void *) == sizeof(I), "64-bit target required");
#ifndef LEVEL
#define LEVEL 0
#endif
#if LEVEL >= 2
typedef struct {
  I v;
} Cell;
#else
typedef struct {
  I v, kind;
} Cell;
#endif
typedef struct {
  I refs, n, cap, rows;
#if LEVEL >= 10
  Cell data[];
#else
  Cell *data;
#endif
} Array;
static _Noreturn void fail(const char *s) {
  fprintf(stderr, "%s\n", s);
  exit(4);
}
#if LEVEL >= 10
// A vector owns its header and cells as a single allocation. The length
// bounds all reads. Uninitialized spare capacity is never exposed or copied.
static size_t storage_bytes(I cap) {
  if (cap < 0 || (uint64_t)cap > (INT64_MAX - sizeof(Array)) / sizeof(Cell))
    fail("Allocation too large");
  return sizeof(Array) + (size_t)cap * sizeof(Cell);
}
I ka_new(I rows, I cap) {
  if (cap == 0)
    cap = 1;
  Array *a = malloc(storage_bytes(cap));
  if (!a)
    fail("Allocation failed");
  a->refs = 1;
  a->n = 0;
  a->cap = cap;
  a->rows = rows;
  return (I)a;
}
#else
static void *allocate(I n, size_t size) {
  if (n < 0 || (uint64_t)n > INT64_MAX / size)
    fail("Allocation too large");
  void *p = calloc(n ? n : 1, size);
  if (!p)
    fail("Allocation failed");
  return p;
}
I ka_new(I rows, I cap) {
  Array *a = allocate(1, sizeof(Array));
  *a = (Array){1, 0, cap, rows, allocate(cap, sizeof(Cell))};
  return (I)a;
}
#endif
I ka_keep(I x) {
  Array *a = (Array *)x;
  if (a->refs == INT64_MAX)
    fail("Reference overflow");
  a->refs++;
  return x;
}
I ka_drop(I x) {
  Array *a = (Array *)x;
  if (!--a->refs) {
    if (a->rows)
      for (I i = 0; i < a->n; i++)
        ka_drop(a->data[i].v);
#if LEVEL < 10
    free(a->data);
#endif
    free(a);
  }
  return 0;
}
I ka_len(I x) { return ((Array *)x)->n; }
#if LEVEL >= 9
// Keep allocation and cleanup off the common indexed store path. A live
// iterator or assignment alias still takes the full detach path.
__attribute__((noinline)) static Array *detach(Array *a) {
#else
static Array *unique(Array *a) {
  if (a->refs == 1)
    return a;
#endif
  Array *b = (Array *)ka_new(a->rows, a->n);
  b->n = a->n;
  memcpy(b->data, a->data, a->n * sizeof(Cell));
  if (a->rows)
    for (I i = 0; i < b->n; i++)
      ka_keep(b->data[i].v);
  ka_drop((I)a);
  return b;
}
#if LEVEL >= 9
__attribute__((always_inline)) static inline Array *unique(Array *a) {
  return a->refs == 1 ? a : detach(a);
}
#endif
static Cell cell(I x, I kind) {
  Cell c = {.v = x};
#if LEVEL < 2
  c.kind = kind;
#else
  (void)kind;
#endif
  return c;
}
// Consumes the array and value, returning the updated array.
I ka_push(I x, I v) {
  Array *a = unique((Array *)x);
  if (a->n == a->cap) {
    if (a->cap > INT64_MAX / 2 / sizeof(Cell))
      fail("Allocation too large");
    a->cap = a->cap ? a->cap * 2 : 4;
#if LEVEL >= 10
    // unique() detached any aliases first. An iterator owns a snapshot
    // and thus cannot have an outstanding view into this allocation.
    Array *next = realloc(a, storage_bytes(a->cap));
    if (!next)
      fail("Allocation failed");
    a = next;
#else
    Cell *next = realloc(a->data, a->cap * sizeof(Cell));
    if (!next)
      fail("Allocation failed");
    a->data = next;
#endif
  }
  a->data[a->n++] = cell(v, a->rows);
  return (I)a;
}
static I resolve(Array *a, I i) {
  I j = i < 0 ? a->n + i : i;
  if ((uint64_t)j >= (uint64_t)a->n) {
    fprintf(stderr, "Index out of bounds: %" PRId64 "\n", i);
    exit(4);
  }
  return j;
}
#if LEVEL >= 1
#define INDEX __attribute__((always_inline))
#else
#define INDEX
#endif
INDEX I ka_get(I x, I i) {
  Array *a = (Array *)x;
  Cell c = a->data[resolve(a, i)];
#if LEVEL < 2
  if (c.kind != a->rows)
    fail("Invalid element type");
#endif
  return a->rows ? ka_keep(c.v) : c.v;
}
// Only integer arrays are admitted for indexed writes. Consumes x.
INDEX I ka_set(I x, I i, I v) {
  Array *a = (Array *)x;
  I j = resolve(a, i);
  if (a->rows)
    fail("Invalid element type");
  a = unique(a);
  a->data[j] = cell(v, 0);
  return (I)a;
}
I ka_reverse(I x) {
  Array *a = unique((Array *)x);
  for (I i = 0; i < a->n / 2; i++) {
    I j = a->n - i - 1;
    Cell t = a->data[i];
    a->data[i] = a->data[j];
    a->data[j] = t;
  }
  return (I)a;
}
I ka_time(void) {
  struct timespec t;
  if (clock_gettime(CLOCK_MONOTONIC, &t))
    fail("Clock unavailable");
  if (t.tv_sec < 0 || t.tv_sec >= (INT64_MAX / 1000000000))
    fail("Clock overflow");
  static I origin = -1;
  I ns = t.tv_sec * 1000000000 + t.tv_nsec;
  if (origin < 0)
    origin = ns;
  return ns - origin;
}
I ka_arith(I op, I x, I y) {
  I z;
  if (op == 0   ? __builtin_add_overflow(x, y, &z)
      : op == 1 ? __builtin_sub_overflow(x, y, &z)
                : __builtin_mul_overflow(x, y, &z))
    fail("Integer overflow");
  return z;
}
I ka_str(I v) {
  char buf[32];
  int n = snprintf(buf, sizeof buf, "%" PRId64, v);
  I x = ka_new(0, n);
  for (int i = 0; i < n; i++)
    x = ka_push(x, buf[i]);
  return x;
}
// Consumes both strings.
I ka_concat(I x, I y) {
  Array *s = (Array *)y;
  for (I i = 0; i < s->n; i++)
    x = ka_push(x, s->data[i].v);
  ka_drop(y);
  return x;
}
I ka_print(I x, I type) {
  if (type == 0)
    printf("%" PRId64, x);
  else if (type == 1)
    fputs(x ? "true" : "false", stdout);
  else {
    Array *a = (Array *)x;
    if (type == 2) {
      for (I i = 0; i < a->n; i++)
        putchar((unsigned char)a->data[i].v);
    } else {
      putchar('[');
      for (I i = 0; i < a->n; i++) {
        if (i)
          fputs(", ", stdout);
        printf("%" PRId64, a->data[i].v);
      }
      putchar(']');
    }
  }
  putchar('\n');
  return 0;
}

// The compiler holds an owning snapshot for the complete loop. Any visible
// mutation therefore detaches. This pointer is never part of the public ABI.
I ka_cells(I x) {
  Array *a = (Array *)x;
  if (a->rows || sizeof(Cell) != sizeof(I))
    fail("Invalid integer view");
  return (I)a->data;
}

I ka_overflow(void) { fail("Integer overflow"); }

// Only selected for statically proven Vector receivers. No dynamic element
// retain is needed. The generic negative-index and bounds contract remains.
INDEX I ka_scalar_get(I x, I i) {
  Array *a = (Array *)x;
  return a->data[resolve(a, i)].v;
}
