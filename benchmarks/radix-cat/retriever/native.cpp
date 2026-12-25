// Standalone Blood/Rattle control. No Kujo linkage. Match radix.rs inputs,
// permutation, timer boundary and stable intermediate/final checks.
#include <algorithm>
#include <cassert>
#include <chrono>
#include <cstdint>
#include <cstdio>
#include <cstdlib>
#include <numeric>
#include <vector>
using Cell = std::uint64_t;
using Cells = std::vector<Cell>;
constexpr Cell N = 1000000;
#ifdef BLOOD_IR
struct Buffer { Cell *data; Cell len; };
extern "C" Cell dog_sort(Buffer *, Buffer *);
extern "C" void __blood_trap_bounds(const char *, Cell, Cell) { std::abort(); }
extern "C" void __blood_trap_integer_overflow(const char *) { std::abort(); }
#else
extern "C" Cell restore_pixels(Cell *, Cell, Cell *, Cell);
#endif

int main() {
    auto file = std::fopen("cat.gray", "rb");
    if (!file) return 1;
    Cells original(N), scratch(N);
    for (Cell i = 0; i < N; ++i) {
        int byte = std::getc(file);
        if (byte == EOF) return 1;
        original[i] = Cell(byte) * N + i;
    }
    if (std::getc(file) != EOF || std::ferror(file)) return 1;
    std::fclose(file);
    std::iota(scratch.begin(), scratch.end(), Cell(0));
    auto pixels = original;
    Cell seed = 42;
    for (int round = 0; round <= 108; ++round) {
        for (Cell i = N - 1; i; --i) {
            seed = seed * 48271 % 2147483647;
            std::swap(pixels[i], pixels[seed % (i + 1)]);
        }
#ifdef VERIFY
        auto expected = pixels;
        std::stable_sort(expected.begin(), expected.end(),
                         [](Cell a, Cell b) { return a % 1000 < b % 1000; });
#endif
        using Clock = std::chrono::steady_clock;
        auto start = Clock::now();
#ifdef BLOOD_IR
        Buffer p{pixels.data(), N}, s{scratch.data(), N};
        auto count = dog_sort(&p, &s);
#else
        auto count = restore_pixels(pixels.data(), N, scratch.data(), N);
#endif
        auto elapsed = Clock::now() - start;
        assert(count == N && pixels == original);
        std::printf("%.6f\n", std::chrono::duration<double, std::milli>(elapsed).count());
#ifdef VERIFY
        assert(scratch == expected);
        break;
#endif
    }
}
