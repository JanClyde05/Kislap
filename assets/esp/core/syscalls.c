// What the C library needs of the chip: where its output goes, where its memory comes from.
#include <errno.h>
#include <reent.h>
#include <stdio.h>
#include <stdlib.h>
#include <sys/stat.h>
#include <sys/time.h>
#include <sys/times.h>
#include <unistd.h>

#include "kislap_host.h"

void *_sbrk(ptrdiff_t more) {
    long was = kislap_call(KISLAP_SBRK, (long)more, 0, 0, 0, 0, 0);
    if (was == -1) {
        errno = ENOMEM;
        return (void *)-1;
    }
    return (void *)was;
}

int _write(int file, const void *bytes, size_t count) {
    (void)file;
    return (int)kislap_call(KISLAP_WRITE, 0, (long)bytes, (long)count, 0, 0, 0);
}

int _read(int file, void *bytes, size_t count) {
    (void)file;
    unsigned char *to = (unsigned char *)bytes;
    size_t got = 0;
    while (got < count) {
        long byte = kislap_call(KISLAP_READ, 0, 0, 0, 0, 0, 0);
        if (byte < 0) {
            break;
        }
        to[got++] = (unsigned char)byte;
    }
    return (int)got;
}

int _close(int file) {
    (void)file;
    return -1;
}

int _fstat(int file, struct stat *status) {
    (void)file;
    status->st_mode = S_IFCHR;
    return 0;
}

int _isatty(int file) {
    (void)file;
    return 1;
}

off_t _lseek(int file, off_t offset, int whence) {
    (void)file;
    (void)offset;
    (void)whence;
    return 0;
}

int _open(const char *name, int flags, int mode) {
    (void)name;
    (void)flags;
    (void)mode;
    errno = ENOENT;
    return -1;
}

int _unlink(const char *name) {
    (void)name;
    errno = ENOENT;
    return -1;
}

int _stat(const char *name, struct stat *status) {
    (void)name;
    (void)status;
    errno = ENOENT;
    return -1;
}

int _link(const char *from, const char *to) {
    (void)from;
    (void)to;
    errno = EMLINK;
    return -1;
}

int _kill(int process, int signal) {
    (void)process;
    (void)signal;
    errno = EINVAL;
    return -1;
}

int _getpid(void) {
    return 1;
}

clock_t _times(struct tms *times) {
    (void)times;
    return (clock_t)(kislap_micros() / 1000);
}

// What is added to the time since the chip started to give the hour of the world, in
// microseconds. Nothing, until the hour has been fetched or set: the chip then counts
// from 1970, as the real one does until it is told better.
int64_t kislap_epoch_base = 0;

int _gettimeofday(struct timeval *now, void *zone) {
    (void)zone;
    uint64_t micros = (uint64_t)(kislap_epoch_base + (int64_t)kislap_micros());
    now->tv_sec = (time_t)(micros / 1000000);
    now->tv_usec = (suseconds_t)(micros % 1000000);
    return 0;
}

int settimeofday(const struct timeval *now, const struct timezone *zone) {
    (void)zone;
    if (!now) {
        return -1;
    }
    kislap_epoch_base = (int64_t)now->tv_sec * 1000000 + (int64_t)now->tv_usec - (int64_t)kislap_micros();
    return 0;
}

void _exit(int code) {
    kislap_call(KISLAP_EXIT, code, 0, 0, 0, 0, 0);
    for (;;) {
    }
}

void abort(void) {
    kislap_call(KISLAP_ABORT, 0, 0, 0, 0, 0, 0);
    for (;;) {
    }
}

// What the compiler names when it sets up the things a sketch makes before `setup`.
void *__dso_handle = 0;

struct _reent *__getreent(void) {
    return _GLOBAL_REENT;
}

// What the compiler calls when a check it put in itself fails.
void __assert_func(const char *file, int line, const char *function, const char *what) {
    static char said[200];
    snprintf(said, sizeof said, "assert failed: %s %s:%d (%s)", function ? function : "?", file, line, what);
    kislap_call(KISLAP_ABORT, (long)said, 0, 0, 0, 0, 0);
    for (;;) {
    }
}

void __stack_chk_fail(void) {
    kislap_call(KISLAP_ABORT, (long)"Stack smashing protect failure!", 0, 0, 0, 0, 0);
    for (;;) {
    }
}

void __cxa_pure_virtual(void) {
    kislap_call(KISLAP_ABORT, (long)"Pure virtual function called!", 0, 0, 0, 0, 0);
    for (;;) {
    }
}

// The routines that wait are run, one after another, until none is left.
void kislap_serve(void) {
    for (;;) {
        long argument = 0;
        long routine = kislap_call2(KISLAP_IRQ_NEXT, 0, 0, 0, 0, 0, 0, &argument);
        if (!routine) {
            return;
        }
        ((void (*)(void *))routine)((void *)argument);
    }
}
