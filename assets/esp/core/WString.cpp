#include "WString.h"

#include <math.h>
#include <stdio.h>

const String emptyString;

String::String(const char *text) {
    if (text) {
        copy(text, strlen(text));
    }
}

String::String(const char *text, unsigned int length) {
    if (text) {
        copy(text, length);
    }
}

String::String(const String &other) {
    copy(other.c_str(), other.len_);
}

String::String(const __FlashStringHelper *text) {
    const char *plain = reinterpret_cast<const char *>(text);
    if (plain) {
        copy(plain, strlen(plain));
    }
}

String::String(String &&other) noexcept {
    move(other);
}

String::String(char c) {
    copy(&c, 1);
}

static unsigned int digits(char *buffer, unsigned long long value, unsigned char base, bool negative) {
    char reversed[70];
    unsigned int count = 0;
    if (base < 2) {
        base = 10;
    }
    do {
        unsigned int digit = (unsigned int)(value % base);
        reversed[count++] = (char)(digit < 10 ? '0' + digit : 'a' + digit - 10);
        value /= base;
    } while (value);
    unsigned int at = 0;
    if (negative) {
        buffer[at++] = '-';
    }
    while (count) {
        buffer[at++] = reversed[--count];
    }
    buffer[at] = 0;
    return at;
}

String::String(unsigned char value, unsigned char base) {
    char buffer[72];
    copy(buffer, digits(buffer, value, base, false));
}

String::String(int value, unsigned char base) : String((long)value, base) {}

String::String(unsigned int value, unsigned char base) {
    char buffer[72];
    copy(buffer, digits(buffer, value, base, false));
}

String::String(long value, unsigned char base) {
    char buffer[72];
    if (base == 10 && value < 0) {
        copy(buffer, digits(buffer, 0ULL - (unsigned long long)value, 10, true));
    } else {
        copy(buffer, digits(buffer, (unsigned long)value, base, false));
    }
}

String::String(unsigned long value, unsigned char base) {
    char buffer[72];
    copy(buffer, digits(buffer, value, base, false));
}

String::String(long long value, unsigned char base) {
    char buffer[72];
    if (base == 10 && value < 0) {
        copy(buffer, digits(buffer, 0ULL - (unsigned long long)value, 10, true));
    } else {
        copy(buffer, digits(buffer, (unsigned long long)value, base, false));
    }
}

String::String(unsigned long long value, unsigned char base) {
    char buffer[72];
    copy(buffer, digits(buffer, value, base, false));
}

String::String(float value, unsigned int decimals) : String((double)value, decimals) {}

String::String(double value, unsigned int decimals) {
    char buffer[400];
    int count = snprintf(buffer, sizeof buffer, "%.*f", (int)(decimals > 30 ? 30 : decimals), value);
    if (count < 0) {
        count = 0;
    }
    copy(buffer, (unsigned int)count < sizeof buffer ? (unsigned int)count : sizeof buffer - 1);
}

String::~String() {
    invalidate();
}

void String::invalidate() {
    free(buffer_);
    buffer_ = nullptr;
    capacity_ = 0;
    len_ = 0;
}

bool String::reserve(unsigned int size) {
    if (buffer_ && capacity_ >= size) {
        return true;
    }
    return changeBuffer(size);
}

bool String::changeBuffer(unsigned int size) {
    // A little more than asked, so that adding a letter at a time does not copy every time.
    unsigned int room = size < 16 ? 16 : size + size / 4;
    char *grown = static_cast<char *>(realloc(buffer_, room + 1));
    if (!grown) {
        return false;
    }
    if (!buffer_) {
        grown[0] = 0;
    }
    buffer_ = grown;
    capacity_ = room;
    return true;
}

void String::setLength(unsigned int length) {
    len_ = length;
    if (buffer_) {
        buffer_[length] = 0;
    }
}

String &String::copy(const char *text, unsigned int length) {
    if (!reserve(length)) {
        invalidate();
        return *this;
    }
    memmove(buffer_, text, length);
    setLength(length);
    return *this;
}

void String::move(String &other) {
    free(buffer_);
    buffer_ = other.buffer_;
    capacity_ = other.capacity_;
    len_ = other.len_;
    other.buffer_ = nullptr;
    other.capacity_ = 0;
    other.len_ = 0;
}

String &String::operator=(const String &other) {
    if (this != &other) {
        copy(other.c_str(), other.len_);
    }
    return *this;
}

String &String::operator=(String &&other) noexcept {
    if (this != &other) {
        move(other);
    }
    return *this;
}

String &String::operator=(const char *text) {
    if (text) {
        copy(text, strlen(text));
    } else {
        invalidate();
    }
    return *this;
}

String &String::operator=(const __FlashStringHelper *text) {
    return *this = reinterpret_cast<const char *>(text);
}

bool String::concat(const char *text, unsigned int length) {
    if (!text) {
        return false;
    }
    if (length == 0) {
        return true;
    }
    unsigned int total = len_ + length;
    // What is added may be a part of this text itself: where it is is kept through the move.
    bool inside = buffer_ && text >= buffer_ && text < buffer_ + len_;
    size_t offset = inside ? (size_t)(text - buffer_) : 0;
    if (!reserve(total)) {
        return false;
    }
    if (inside) {
        text = buffer_ + offset;
    }
    memmove(buffer_ + len_, text, length);
    setLength(total);
    return true;
}

bool String::concat(const String &text) {
    return concat(text.c_str(), text.len_);
}

bool String::concat(const char *text) {
    return text ? concat(text, strlen(text)) : false;
}

bool String::concat(const __FlashStringHelper *text) {
    return concat(reinterpret_cast<const char *>(text));
}

bool String::concat(char c) {
    return concat(&c, 1);
}

bool String::concat(unsigned char value) {
    return concat(String(value));
}

bool String::concat(int value) {
    return concat(String(value));
}

bool String::concat(unsigned int value) {
    return concat(String(value));
}

bool String::concat(long value) {
    return concat(String(value));
}

bool String::concat(unsigned long value) {
    return concat(String(value));
}

bool String::concat(long long value) {
    return concat(String(value));
}

bool String::concat(unsigned long long value) {
    return concat(String(value));
}

bool String::concat(float value) {
    return concat(String(value));
}

bool String::concat(double value) {
    return concat(String(value));
}

int String::compareTo(const String &other) const {
    return strcmp(c_str(), other.c_str());
}

bool String::equals(const String &other) const {
    return len_ == other.len_ && compareTo(other) == 0;
}

bool String::equals(const char *text) const {
    return strcmp(c_str(), text ? text : "") == 0;
}

bool String::equalsIgnoreCase(const String &other) const {
    if (len_ != other.len_) {
        return false;
    }
    const char *a = c_str();
    const char *b = other.c_str();
    while (*a) {
        if (tolower((unsigned char)*a++) != tolower((unsigned char)*b++)) {
            return false;
        }
    }
    return true;
}

bool String::equalsConstantTime(const String &other) const {
    if (len_ != other.len_) {
        return false;
    }
    unsigned char differs = 0;
    for (unsigned int i = 0; i < len_; ++i) {
        differs |= (unsigned char)(buffer_[i] ^ other.buffer_[i]);
    }
    return differs == 0;
}

bool String::startsWith(const String &prefix) const {
    return startsWith(prefix, 0);
}

bool String::startsWith(const String &prefix, unsigned int offset) const {
    if (offset > len_ || prefix.len_ > len_ - offset) {
        return false;
    }
    return strncmp(c_str() + offset, prefix.c_str(), prefix.len_) == 0;
}

bool String::endsWith(const String &suffix) const {
    if (suffix.len_ > len_) {
        return false;
    }
    return strcmp(c_str() + len_ - suffix.len_, suffix.c_str()) == 0;
}

char String::charAt(unsigned int index) const {
    return index < len_ ? buffer_[index] : 0;
}

void String::setCharAt(unsigned int index, char c) {
    if (index < len_) {
        buffer_[index] = c;
    }
}

char String::operator[](unsigned int index) const {
    return charAt(index);
}

char &String::operator[](unsigned int index) {
    static char nothing;
    if (index >= len_ || !buffer_) {
        nothing = 0;
        return nothing;
    }
    return buffer_[index];
}

void String::getBytes(unsigned char *buffer, unsigned int size, unsigned int index) const {
    if (!size || !buffer) {
        return;
    }
    if (index >= len_) {
        buffer[0] = 0;
        return;
    }
    unsigned int count = size - 1;
    if (count > len_ - index) {
        count = len_ - index;
    }
    memcpy(buffer, buffer_ + index, count);
    buffer[count] = 0;
}

int String::indexOf(char c, unsigned int from) const {
    if (from >= len_) {
        return -1;
    }
    const char *found = strchr(buffer_ + from, c);
    return found ? (int)(found - buffer_) : -1;
}

int String::indexOf(const String &text, unsigned int from) const {
    if (from >= len_) {
        return -1;
    }
    const char *found = strstr(buffer_ + from, text.c_str());
    return found ? (int)(found - buffer_) : -1;
}

int String::lastIndexOf(char c) const {
    return len_ ? lastIndexOf(c, len_ - 1) : -1;
}

int String::lastIndexOf(char c, unsigned int from) const {
    if (!len_) {
        return -1;
    }
    if (from >= len_) {
        from = len_ - 1;
    }
    for (int at = (int)from; at >= 0; --at) {
        if (buffer_[at] == c) {
            return at;
        }
    }
    return -1;
}

int String::lastIndexOf(const String &text) const {
    return lastIndexOf(text, len_ >= text.len_ ? len_ - text.len_ : 0);
}

int String::lastIndexOf(const String &text, unsigned int from) const {
    if (text.len_ == 0 || len_ == 0 || text.len_ > len_) {
        return -1;
    }
    if (from > len_ - text.len_) {
        from = len_ - text.len_;
    }
    for (int at = (int)from; at >= 0; --at) {
        if (strncmp(buffer_ + at, text.c_str(), text.len_) == 0) {
            return at;
        }
    }
    return -1;
}

String String::substring(unsigned int from, unsigned int to) const {
    if (from > to) {
        unsigned int swap = from;
        from = to;
        to = swap;
    }
    if (from >= len_) {
        return String();
    }
    if (to > len_) {
        to = len_;
    }
    return String(buffer_ + from, to - from);
}

void String::replace(char find, char with) {
    for (unsigned int i = 0; i < len_; ++i) {
        if (buffer_[i] == find) {
            buffer_[i] = with;
        }
    }
}

void String::replace(const String &find, const String &with) {
    if (len_ == 0 || find.len_ == 0) {
        return;
    }
    String made;
    const char *from = buffer_;
    for (;;) {
        const char *found = strstr(from, find.c_str());
        if (!found) {
            break;
        }
        made.concat(from, (unsigned int)(found - from));
        made.concat(with);
        from = found + find.len_;
    }
    if (from == buffer_) {
        return;
    }
    made.concat(from);
    move(made);
}

void String::remove(unsigned int index) {
    remove(index, (unsigned int)-1);
}

void String::remove(unsigned int index, unsigned int count) {
    if (index >= len_ || count == 0) {
        return;
    }
    if (count > len_ - index) {
        count = len_ - index;
    }
    memmove(buffer_ + index, buffer_ + index + count, len_ - index - count);
    setLength(len_ - count);
}

void String::toLowerCase() {
    for (unsigned int i = 0; i < len_; ++i) {
        buffer_[i] = (char)tolower((unsigned char)buffer_[i]);
    }
}

void String::toUpperCase() {
    for (unsigned int i = 0; i < len_; ++i) {
        buffer_[i] = (char)toupper((unsigned char)buffer_[i]);
    }
}

void String::trim() {
    if (!len_) {
        return;
    }
    unsigned int from = 0;
    while (from < len_ && isspace((unsigned char)buffer_[from])) {
        ++from;
    }
    unsigned int to = len_;
    while (to > from && isspace((unsigned char)buffer_[to - 1])) {
        --to;
    }
    memmove(buffer_, buffer_ + from, to - from);
    setLength(to - from);
}

long String::toInt() const {
    return buffer_ ? atol(buffer_) : 0;
}

float String::toFloat() const {
    return buffer_ ? (float)atof(buffer_) : 0;
}

double String::toDouble() const {
    return buffer_ ? atof(buffer_) : 0;
}
