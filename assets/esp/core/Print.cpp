#include "Print.h"

#include <math.h>
#include <stdarg.h>
#include <stdio.h>
#include <stdlib.h>

size_t Print::write(const uint8_t *bytes, size_t count) {
    size_t written = 0;
    while (count--) {
        written += write(*bytes++);
    }
    return written;
}

size_t Print::vprintf(const char *format, va_list arguments) {
    char local[128];
    char *buffer = local;
    va_list copy;
    va_copy(copy, arguments);
    int length = vsnprintf(local, sizeof local, format, copy);
    va_end(copy);
    if (length < 0) {
        return 0;
    }
    if ((size_t)length >= sizeof local) {
        buffer = static_cast<char *>(malloc((size_t)length + 1));
        if (!buffer) {
            return 0;
        }
        vsnprintf(buffer, (size_t)length + 1, format, arguments);
    }
    size_t written = write(reinterpret_cast<const uint8_t *>(buffer), (size_t)length);
    if (buffer != local) {
        free(buffer);
    }
    return written;
}

size_t Print::printf(const char *format, ...) {
    va_list arguments;
    va_start(arguments, format);
    size_t written = vprintf(format, arguments);
    va_end(arguments);
    return written;
}

size_t Print::printNumber(unsigned long long value, uint8_t base) {
    char buffer[8 * sizeof(long long) + 1];
    char *at = &buffer[sizeof buffer - 1];
    *at = 0;
    if (base < 2) {
        base = 10;
    }
    do {
        unsigned digit = (unsigned)(value % base);
        value /= base;
        *--at = (char)(digit < 10 ? digit + '0' : digit + 'A' - 10);
    } while (value);
    return write(at);
}

size_t Print::print(long value, int base) {
    if (base == 0) {
        return write(static_cast<uint8_t>(value));
    }
    if (base == 10 && value < 0) {
        size_t sign = print('-');
        return sign + printNumber(0ULL - (unsigned long long)value, 10);
    }
    return printNumber((unsigned long)value, (uint8_t)base);
}

size_t Print::print(unsigned long value, int base) {
    if (base == 0) {
        return write(static_cast<uint8_t>(value));
    }
    return printNumber(value, (uint8_t)base);
}

size_t Print::print(long long value, int base) {
    if (base == 0) {
        return write(static_cast<uint8_t>(value));
    }
    if (base == 10 && value < 0) {
        size_t sign = print('-');
        return sign + printNumber(0ULL - (unsigned long long)value, 10);
    }
    return printNumber((unsigned long long)value, (uint8_t)base);
}

size_t Print::print(unsigned long long value, int base) {
    if (base == 0) {
        return write(static_cast<uint8_t>(value));
    }
    return printNumber(value, (uint8_t)base);
}

size_t Print::print(double value, int digits) {
    if (isnan(value)) {
        return print("nan");
    }
    if (isinf(value)) {
        return print("inf");
    }
    if (value > 4294967040.0 || value < -4294967040.0) {
        return print("ovf");
    }
    size_t count = 0;
    if (value < 0.0) {
        count += print('-');
        value = -value;
    }
    // Rounded as the first Arduinos round: half of the last digit is added, and the rest cut.
    double rounding = 0.5;
    for (int i = 0; i < digits; ++i) {
        rounding /= 10.0;
    }
    value += rounding;
    unsigned long whole = (unsigned long)value;
    double remainder = value - (double)whole;
    count += print(whole);
    if (digits > 0) {
        count += print('.');
    }
    while (digits-- > 0) {
        remainder *= 10.0;
        unsigned int digit = (unsigned int)remainder;
        count += print(digit);
        remainder -= digit;
    }
    return count;
}

size_t Print::print(struct tm *time, const char *format) {
    const char *shape = format ? format : "%c";
    char buffer[64];
    size_t written = strftime(buffer, sizeof buffer, shape, time);
    return written ? write(buffer, written) : 0;
}
