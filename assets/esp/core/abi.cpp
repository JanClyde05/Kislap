// What C++ asks of the system under it, kept small. The library of the compiler would
// answer a failure by throwing, and bring with it everything that throwing needs; a chip
// does as the Arduino cores do: memory that cannot be had is nullptr or the end, and what
// cannot go on stops the sketch with a line that says why.
#include <stdlib.h>

#include <new>

#include "kislap_host.h"

static void stop(const char *why) __attribute__((noreturn));
static void stop(const char *why) {
    kislap_call(KISLAP_ABORT, (long)why, 0, 0, 0, 0, 0);
    for (;;) {
    }
}

void *operator new(size_t size) {
    void *made = malloc(size ? size : 1);
    if (!made) {
        stop("Out of memory: new could not have what it asked for.");
    }
    return made;
}

void *operator new[](size_t size) {
    return operator new(size);
}

void *operator new(size_t size, const std::nothrow_t &) noexcept {
    return malloc(size ? size : 1);
}

void *operator new[](size_t size, const std::nothrow_t &) noexcept {
    return malloc(size ? size : 1);
}

void operator delete(void *block) noexcept {
    free(block);
}

void operator delete[](void *block) noexcept {
    free(block);
}

void operator delete(void *block, size_t) noexcept {
    free(block);
}

void operator delete[](void *block, size_t) noexcept {
    free(block);
}

void operator delete(void *block, const std::nothrow_t &) noexcept {
    free(block);
}

void operator delete[](void *block, const std::nothrow_t &) noexcept {
    free(block);
}

namespace std {

void __throw_bad_alloc() {
    stop("Out of memory.");
}

void __throw_bad_array_new_length() {
    stop("An array was asked for with a length that cannot be.");
}

void __throw_bad_function_call() {
    stop("A routine that was never set was called (an empty std::function).");
}

void __throw_length_error(const char *what) {
    stop(what);
}

void __throw_logic_error(const char *what) {
    stop(what);
}

void __throw_out_of_range(const char *what) {
    stop(what);
}

void __throw_out_of_range_fmt(const char *what, ...) {
    stop(what);
}

void __throw_invalid_argument(const char *what) {
    stop(what);
}

void __throw_runtime_error(const char *what) {
    stop(what);
}

void __throw_overflow_error(const char *what) {
    stop(what);
}

}  // namespace std
