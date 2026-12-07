// The String of Arduino: a text that grows as it is added to.
#ifndef String_class_h
#define String_class_h
#ifdef __cplusplus

#include <ctype.h>
#include <stdint.h>
#include <stdlib.h>
#include <string.h>

#include "pgmspace.h"

class __FlashStringHelper;
#define FPSTR(pointer) (reinterpret_cast<const __FlashStringHelper *>(pointer))
#define F(text) (FPSTR(PSTR(text)))

class StringSumHelper;

class String {
  public:
    String(const char *text = "");
    String(const char *text, unsigned int length);
    String(const uint8_t *text, unsigned int length) : String(reinterpret_cast<const char *>(text), length) {}
    String(const String &other);
    String(const __FlashStringHelper *text);
    String(String &&other) noexcept;
    explicit String(char c);
    explicit String(unsigned char value, unsigned char base = 10);
    explicit String(int value, unsigned char base = 10);
    explicit String(unsigned int value, unsigned char base = 10);
    explicit String(long value, unsigned char base = 10);
    explicit String(unsigned long value, unsigned char base = 10);
    explicit String(long long value, unsigned char base = 10);
    explicit String(unsigned long long value, unsigned char base = 10);
    explicit String(float value, unsigned int decimals = 2);
    explicit String(double value, unsigned int decimals = 2);
    ~String();

    bool reserve(unsigned int size);
    unsigned int length() const { return len_; }
    void clear() { setLength(0); }
    bool isEmpty() const { return len_ == 0; }

    String &operator=(const String &other);
    String &operator=(const char *text);
    String &operator=(const __FlashStringHelper *text);
    String &operator=(String &&other) noexcept;

    bool concat(const String &text);
    bool concat(const char *text);
    bool concat(const char *text, unsigned int length);
    bool concat(const uint8_t *text, unsigned int length) { return concat(reinterpret_cast<const char *>(text), length); }
    bool concat(const __FlashStringHelper *text);
    bool concat(char c);
    bool concat(unsigned char value);
    bool concat(int value);
    bool concat(unsigned int value);
    bool concat(long value);
    bool concat(unsigned long value);
    bool concat(long long value);
    bool concat(unsigned long long value);
    bool concat(float value);
    bool concat(double value);

    template <typename T> String &operator+=(const T &value) {
        concat(value);
        return *this;
    }

    friend StringSumHelper &operator+(const StringSumHelper &left, const String &right);
    friend StringSumHelper &operator+(const StringSumHelper &left, const char *right);
    friend StringSumHelper &operator+(const StringSumHelper &left, char right);
    friend StringSumHelper &operator+(const StringSumHelper &left, unsigned char right);
    friend StringSumHelper &operator+(const StringSumHelper &left, int right);
    friend StringSumHelper &operator+(const StringSumHelper &left, unsigned int right);
    friend StringSumHelper &operator+(const StringSumHelper &left, long right);
    friend StringSumHelper &operator+(const StringSumHelper &left, unsigned long right);
    friend StringSumHelper &operator+(const StringSumHelper &left, long long right);
    friend StringSumHelper &operator+(const StringSumHelper &left, unsigned long long right);
    friend StringSumHelper &operator+(const StringSumHelper &left, float right);
    friend StringSumHelper &operator+(const StringSumHelper &left, double right);
    friend StringSumHelper &operator+(const StringSumHelper &left, const __FlashStringHelper *right);

    explicit operator bool() const { return true; }
    int compareTo(const String &other) const;
    bool equals(const String &other) const;
    bool equals(const char *text) const;
    bool operator==(const String &other) const { return equals(other); }
    bool operator==(const char *text) const { return equals(text); }
    bool operator!=(const String &other) const { return !equals(other); }
    bool operator!=(const char *text) const { return !equals(text); }
    bool operator<(const String &other) const { return compareTo(other) < 0; }
    bool operator>(const String &other) const { return compareTo(other) > 0; }
    bool operator<=(const String &other) const { return compareTo(other) <= 0; }
    bool operator>=(const String &other) const { return compareTo(other) >= 0; }
    bool equalsIgnoreCase(const String &other) const;
    bool equalsConstantTime(const String &other) const;
    bool startsWith(const String &prefix) const;
    bool startsWith(const char *prefix) const { return startsWith(String(prefix)); }
    bool startsWith(const String &prefix, unsigned int offset) const;
    bool endsWith(const String &suffix) const;
    bool endsWith(const char *suffix) const { return endsWith(String(suffix)); }

    char charAt(unsigned int index) const;
    void setCharAt(unsigned int index, char c);
    char operator[](unsigned int index) const;
    char &operator[](unsigned int index);
    void getBytes(unsigned char *buffer, unsigned int size, unsigned int index = 0) const;
    void toCharArray(char *buffer, unsigned int size, unsigned int index = 0) const { getBytes(reinterpret_cast<unsigned char *>(buffer), size, index); }
    const char *c_str() const { return buffer_ ? buffer_ : ""; }
    char *begin() { return buffer_; }
    char *end() { return buffer_ + len_; }
    const char *begin() const { return c_str(); }
    const char *end() const { return c_str() + len_; }

    int indexOf(char c) const { return indexOf(c, 0); }
    int indexOf(char c, unsigned int from) const;
    int indexOf(const String &text) const { return indexOf(text, 0); }
    int indexOf(const String &text, unsigned int from) const;
    int indexOf(const char *text) const { return indexOf(String(text), 0); }
    int indexOf(const char *text, unsigned int from) const { return indexOf(String(text), from); }
    int lastIndexOf(char c) const;
    int lastIndexOf(char c, unsigned int from) const;
    int lastIndexOf(const String &text) const;
    int lastIndexOf(const String &text, unsigned int from) const;
    String substring(unsigned int from) const { return substring(from, len_); }
    String substring(unsigned int from, unsigned int to) const;

    void replace(char find, char with);
    void replace(const String &find, const String &with);
    void replace(const char *find, const char *with) { replace(String(find), String(with)); }
    void replace(const char *find, const String &with) { replace(String(find), with); }
    void replace(const String &find, const char *with) { replace(find, String(with)); }
    void remove(unsigned int index);
    void remove(unsigned int index, unsigned int count);
    void toLowerCase();
    void toUpperCase();
    void trim();

    long toInt() const;
    float toFloat() const;
    double toDouble() const;

  protected:
    char *buffer_ = nullptr;
    unsigned int capacity_ = 0;
    unsigned int len_ = 0;

    void invalidate();
    bool changeBuffer(unsigned int size);
    void setLength(unsigned int length);
    String &copy(const char *text, unsigned int length);
    void move(String &other);
};

class StringSumHelper : public String {
  public:
    StringSumHelper(const String &text) : String(text) {}
    StringSumHelper(const char *text) : String(text) {}
    StringSumHelper(char c) : String(c) {}
    StringSumHelper(unsigned char value) : String(value) {}
    StringSumHelper(int value) : String(value) {}
    StringSumHelper(unsigned int value) : String(value) {}
    StringSumHelper(long value) : String(value) {}
    StringSumHelper(unsigned long value) : String(value) {}
    StringSumHelper(long long value) : String(value) {}
    StringSumHelper(unsigned long long value) : String(value) {}
    StringSumHelper(float value) : String(value) {}
    StringSumHelper(double value) : String(value) {}
    StringSumHelper(const __FlashStringHelper *text) : String(text) {}
};

inline StringSumHelper &operator+(const StringSumHelper &left, const String &right) {
    StringSumHelper &sum = const_cast<StringSumHelper &>(left);
    sum.concat(right);
    return sum;
}
#define KISLAP_STRING_SUM(type)                                                     \
    inline StringSumHelper &operator+(const StringSumHelper &left, type right) {   \
        StringSumHelper &sum = const_cast<StringSumHelper &>(left);                 \
        sum.concat(right);                                                          \
        return sum;                                                                 \
    }
KISLAP_STRING_SUM(const char *)
KISLAP_STRING_SUM(char)
KISLAP_STRING_SUM(unsigned char)
KISLAP_STRING_SUM(int)
KISLAP_STRING_SUM(unsigned int)
KISLAP_STRING_SUM(long)
KISLAP_STRING_SUM(unsigned long)
KISLAP_STRING_SUM(long long)
KISLAP_STRING_SUM(unsigned long long)
KISLAP_STRING_SUM(float)
KISLAP_STRING_SUM(double)
KISLAP_STRING_SUM(const __FlashStringHelper *)
#undef KISLAP_STRING_SUM

inline bool operator==(const char *left, const String &right) {
    return right.equals(left);
}
inline bool operator!=(const char *left, const String &right) {
    return !right.equals(left);
}

extern const String emptyString;

#endif
#endif
