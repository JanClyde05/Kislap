// Something that can be read from as well as printed to.
#ifndef Stream_h
#define Stream_h

#include <inttypes.h>

#include "Print.h"

class Stream : public Print {
  public:
    virtual int available() = 0;
    virtual int read() = 0;
    virtual int peek() = 0;

    Stream() {}
    virtual ~Stream() {}

    void setTimeout(unsigned long timeout) { timeout_ = timeout; }
    unsigned long getTimeout(void) { return timeout_; }

    bool find(const char *target);
    bool find(uint8_t *target) { return find(reinterpret_cast<char *>(target)); }
    bool find(const char *target, size_t length);
    bool find(const uint8_t *target, size_t length) { return find(reinterpret_cast<const char *>(target), length); }
    bool find(char target) { return find(&target, 1); }
    bool findUntil(const char *target, const char *terminator);
    bool findUntil(const char *target, size_t targetLength, const char *terminator, size_t terminatorLength);

    long parseInt();
    float parseFloat();

    virtual size_t readBytes(char *buffer, size_t length);
    virtual size_t readBytes(uint8_t *buffer, size_t length) { return readBytes(reinterpret_cast<char *>(buffer), length); }
    size_t readBytesUntil(char terminator, char *buffer, size_t length);
    size_t readBytesUntil(char terminator, uint8_t *buffer, size_t length) { return readBytesUntil(terminator, reinterpret_cast<char *>(buffer), length); }
    virtual String readString();
    String readStringUntil(char terminator);

  protected:
    unsigned long timeout_ = 1000;
    int timedRead();
    int timedPeek();
    int peekNextDigit();
    long parseInt(char skip);
    float parseFloat(char skip);
};

#endif
