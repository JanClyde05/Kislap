#include "Stream.h"

#include "Arduino.h"

#define NO_SKIP_CHAR 1

int Stream::timedRead() {
    unsigned long began = millis();
    do {
        int c = read();
        if (c >= 0) {
            return c;
        }
        delay(1);
    } while (millis() - began < timeout_);
    return -1;
}

int Stream::timedPeek() {
    unsigned long began = millis();
    do {
        int c = peek();
        if (c >= 0) {
            return c;
        }
        delay(1);
    } while (millis() - began < timeout_);
    return -1;
}

int Stream::peekNextDigit() {
    for (;;) {
        int c = timedPeek();
        if (c < 0 || c == '-' || (c >= '0' && c <= '9')) {
            return c;
        }
        read();
    }
}

bool Stream::find(const char *target) {
    return findUntil(target, strlen(target), nullptr, 0);
}

bool Stream::find(const char *target, size_t length) {
    return findUntil(target, length, nullptr, 0);
}

bool Stream::findUntil(const char *target, const char *terminator) {
    return findUntil(target, strlen(target), terminator, strlen(terminator));
}

bool Stream::findUntil(const char *target, size_t targetLength, const char *terminator, size_t terminatorLength) {
    if (!target || *target == 0) {
        return true;
    }
    size_t index = 0, ended = 0;
    int c;
    while ((c = timedRead()) > 0) {
        if (c != target[index]) {
            index = 0;
        }
        if (c == target[index]) {
            if (++index >= targetLength) {
                return true;
            }
        }
        if (terminatorLength > 0 && c == terminator[ended]) {
            if (++ended >= terminatorLength) {
                return false;
            }
        } else {
            ended = 0;
        }
    }
    return false;
}

long Stream::parseInt() {
    return parseInt(NO_SKIP_CHAR);
}

long Stream::parseInt(char skip) {
    bool negative = false;
    long value = 0;
    int c = peekNextDigit();
    if (c < 0) {
        return 0;
    }
    do {
        if (c == skip) {
        } else if (c == '-') {
            negative = true;
        } else if (c >= '0' && c <= '9') {
            value = value * 10 + c - '0';
        }
        read();
        c = timedPeek();
    } while ((c >= '0' && c <= '9') || c == skip);
    return negative ? -value : value;
}

float Stream::parseFloat() {
    return parseFloat(NO_SKIP_CHAR);
}

float Stream::parseFloat(char skip) {
    bool negative = false, fraction = false;
    long value = 0;
    float scale = 1.0f;
    int c = peekNextDigit();
    if (c < 0) {
        return 0;
    }
    do {
        if (c == skip) {
        } else if (c == '-') {
            negative = true;
        } else if (c == '.') {
            fraction = true;
        } else if (c >= '0' && c <= '9') {
            value = value * 10 + c - '0';
            if (fraction) {
                scale *= 0.1f;
            }
        }
        read();
        c = timedPeek();
    } while ((c >= '0' && c <= '9') || c == '.' || c == skip);
    float result = (float)value * (fraction ? scale : 1.0f);
    return negative ? -result : result;
}

size_t Stream::readBytes(char *buffer, size_t length) {
    size_t count = 0;
    while (count < length) {
        int c = timedRead();
        if (c < 0) {
            break;
        }
        *buffer++ = (char)c;
        ++count;
    }
    return count;
}

size_t Stream::readBytesUntil(char terminator, char *buffer, size_t length) {
    size_t index = 0;
    while (index < length) {
        int c = timedRead();
        if (c < 0 || c == terminator) {
            break;
        }
        *buffer++ = (char)c;
        ++index;
    }
    return index;
}

String Stream::readString() {
    String text;
    int c = timedRead();
    while (c >= 0) {
        text += (char)c;
        c = timedRead();
    }
    return text;
}

String Stream::readStringUntil(char terminator) {
    String text;
    int c = timedRead();
    while (c >= 0 && c != terminator) {
        text += (char)c;
        c = timedRead();
    }
    return text;
}
