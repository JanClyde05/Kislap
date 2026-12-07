// An address on a network: four numbers.
#ifndef IPAddress_h
#define IPAddress_h

#include <stdint.h>

#include "Printable.h"
#include "WString.h"

class IPAddress : public Printable {
  public:
    IPAddress() : IPAddress(0, 0, 0, 0) {}
    IPAddress(uint8_t a, uint8_t b, uint8_t c, uint8_t d) {
        bytes_[0] = a;
        bytes_[1] = b;
        bytes_[2] = c;
        bytes_[3] = d;
    }
    IPAddress(uint32_t address) { memcpy(bytes_, &address, 4); }
    IPAddress(int address) : IPAddress(static_cast<uint32_t>(address)) {}
    IPAddress(const uint8_t *address) { memcpy(bytes_, address, 4); }
    IPAddress(const char *text) { fromString(text); }

    bool fromString(const char *text);
    bool fromString(const String &text) { return fromString(text.c_str()); }

    operator uint32_t() const {
        uint32_t value;
        memcpy(&value, bytes_, 4);
        return value;
    }
    bool operator==(const IPAddress &other) const { return memcmp(bytes_, other.bytes_, 4) == 0; }
    bool operator!=(const IPAddress &other) const { return !(*this == other); }
    bool operator==(const uint8_t *other) const { return memcmp(bytes_, other, 4) == 0; }
    uint8_t operator[](int index) const { return bytes_[index & 3]; }
    uint8_t &operator[](int index) { return bytes_[index & 3]; }
    IPAddress &operator=(const uint8_t *address) {
        memcpy(bytes_, address, 4);
        return *this;
    }
    IPAddress &operator=(uint32_t address) {
        memcpy(bytes_, &address, 4);
        return *this;
    }

    size_t printTo(Print &to) const override;
    String toString() const;

  private:
    uint8_t bytes_[4];
};

extern const IPAddress INADDR_NONE;
#define IPADDR_NONE INADDR_NONE

#endif
