// The two-wire bus, I2C. `Wire` is the chip's first bus and `Wire1` its second; each is
// put on whichever two pins a sketch names.
#ifndef TwoWire_h
#define TwoWire_h

#include <stddef.h>
#include <stdint.h>

#include "Stream.h"

#ifndef I2C_BUFFER_LENGTH
#define I2C_BUFFER_LENGTH 128
#endif
#define WIRE_HAS_END 1
#define WIRE_HAS_BUFFER_SIZE 1
#define WIRE_HAS_TIMEOUT 1

class TwoWire : public Stream {
  public:
    explicit TwoWire(uint8_t bus);
    ~TwoWire();

    bool setPins(int sda, int scl);
    bool begin(int sda, int scl, uint32_t frequency = 0);
    bool begin() { return begin(-1, -1, static_cast<uint32_t>(0)); }
    bool begin(uint8_t address) {
        (void)address;
        return false;
    }
    bool end();
    size_t setBufferSize(size_t size);
    void setTimeOut(uint16_t milliseconds) { timeout_ = milliseconds; }
    uint16_t getTimeOut() { return timeout_; }
    bool setClock(uint32_t frequency);
    uint32_t getClock() { return hertz_; }

    void beginTransmission(uint16_t address);
    void beginTransmission(uint8_t address) { beginTransmission(static_cast<uint16_t>(address)); }
    void beginTransmission(int address) { beginTransmission(static_cast<uint16_t>(address)); }
    uint8_t endTransmission(bool sendStop);
    uint8_t endTransmission(void) { return endTransmission(true); }

    size_t requestFrom(uint16_t address, size_t size, bool sendStop);
    uint8_t requestFrom(uint16_t address, uint8_t size, bool sendStop) { return static_cast<uint8_t>(requestFrom(address, static_cast<size_t>(size), sendStop)); }
    uint8_t requestFrom(uint16_t address, uint8_t size, uint8_t sendStop) { return static_cast<uint8_t>(requestFrom(address, static_cast<size_t>(size), sendStop != 0)); }
    size_t requestFrom(uint8_t address, size_t length, bool sendStop) { return requestFrom(static_cast<uint16_t>(address), length, sendStop); }
    uint8_t requestFrom(uint16_t address, uint8_t size) { return static_cast<uint8_t>(requestFrom(address, static_cast<size_t>(size), true)); }
    uint8_t requestFrom(uint8_t address, uint8_t size, uint8_t sendStop) { return static_cast<uint8_t>(requestFrom(static_cast<uint16_t>(address), static_cast<size_t>(size), sendStop != 0)); }
    uint8_t requestFrom(uint8_t address, uint8_t size) { return static_cast<uint8_t>(requestFrom(static_cast<uint16_t>(address), static_cast<size_t>(size), true)); }
    uint8_t requestFrom(int address, int size, int sendStop) { return static_cast<uint8_t>(requestFrom(static_cast<uint16_t>(address), static_cast<size_t>(size), sendStop != 0)); }
    uint8_t requestFrom(int address, int size) { return static_cast<uint8_t>(requestFrom(static_cast<uint16_t>(address), static_cast<size_t>(size), true)); }

    size_t write(uint8_t byte) override;
    size_t write(const uint8_t *bytes, size_t count) override;
    int available(void) override;
    int read(void) override;
    int peek(void) override;
    void flush(void) override;

    inline size_t write(const char *text) { return write(reinterpret_cast<const uint8_t *>(text), strlen(text)); }
    inline size_t write(unsigned long value) { return write(static_cast<uint8_t>(value)); }
    inline size_t write(long value) { return write(static_cast<uint8_t>(value)); }
    inline size_t write(unsigned int value) { return write(static_cast<uint8_t>(value)); }
    inline size_t write(int value) { return write(static_cast<uint8_t>(value)); }

  private:
    uint8_t bus_;
    int sda_ = -1;
    int scl_ = -1;
    bool begun_ = false;
    uint32_t hertz_ = 100000;
    uint16_t timeout_ = 50;
    size_t size_ = I2C_BUFFER_LENGTH;
    uint8_t *rx_ = nullptr;
    size_t rxLength_ = 0;
    size_t rxIndex_ = 0;
    uint8_t *tx_ = nullptr;
    size_t txLength_ = 0;
    uint16_t txAddress_ = 0;
    // A write that was ended without a stop: it goes out with the read that follows.
    bool held_ = false;

    bool buffers();
    long transfer(uint16_t address, const uint8_t *out, size_t outLength, uint8_t *in, size_t inLength, long *got);
};

extern TwoWire Wire;
extern TwoWire Wire1;

#endif
