// The serial ports. `Serial` is the one the monitor of the lab listens to: on a real board
// its USB plug. `Serial0`, `Serial1` and `Serial2` are the chip's own ports on its pins.
#ifndef HardwareSerial_h
#define HardwareSerial_h

#include <inttypes.h>

#include "Stream.h"

enum SerialConfig {
    SERIAL_5N1 = 0x8000010,
    SERIAL_6N1 = 0x8000014,
    SERIAL_7N1 = 0x8000018,
    SERIAL_8N1 = 0x800001c,
    SERIAL_5N2 = 0x8000030,
    SERIAL_6N2 = 0x8000034,
    SERIAL_7N2 = 0x8000038,
    SERIAL_8N2 = 0x800003c,
    SERIAL_5E1 = 0x8000012,
    SERIAL_6E1 = 0x8000016,
    SERIAL_7E1 = 0x800001a,
    SERIAL_8E1 = 0x800001e,
    SERIAL_5E2 = 0x8000032,
    SERIAL_6E2 = 0x8000036,
    SERIAL_7E2 = 0x800003a,
    SERIAL_8E2 = 0x800003e,
    SERIAL_5O1 = 0x8000013,
    SERIAL_6O1 = 0x8000017,
    SERIAL_7O1 = 0x800001b,
    SERIAL_8O1 = 0x800001f,
    SERIAL_5O2 = 0x8000033,
    SERIAL_6O2 = 0x8000037,
    SERIAL_7O2 = 0x800003b,
    SERIAL_8O2 = 0x800003f
};

class HardwareSerial : public Stream {
  public:
    explicit HardwareSerial(uint8_t port) : port_(port) {}

    void begin(unsigned long baud = 115200, uint32_t config = SERIAL_8N1, int8_t rxPin = -1, int8_t txPin = -1, bool invert = false, unsigned long timeout = 20000UL, uint8_t rxFifoFull = 120);
    void end(bool fullyTerminate = true);
    void updateBaudRate(unsigned long baud);
    uint32_t baudRate() { return baud_; }
    bool setPins(int8_t rxPin, int8_t txPin, int8_t ctsPin = -1, int8_t rtsPin = -1);
    size_t setRxBufferSize(size_t size) { return size; }
    size_t setTxBufferSize(size_t size) { return size; }
    void setDebugOutput(bool) {}
    void setTxTimeoutMs(uint32_t) {}
    void setRxTimeout(uint8_t) {}
    bool isConnected() { return true; }

    int available(void) override;
    int availableForWrite(void) override { return 128; }
    int peek(void) override;
    int read(void) override;
    size_t read(uint8_t *buffer, size_t size);
    size_t read(char *buffer, size_t size) { return read(reinterpret_cast<uint8_t *>(buffer), size); }
    size_t readBytes(uint8_t *buffer, size_t length) override;
    size_t readBytes(char *buffer, size_t length) override { return readBytes(reinterpret_cast<uint8_t *>(buffer), length); }
    void flush(void) override {}
    void flush(bool) {}
    size_t write(uint8_t byte) override;
    size_t write(const uint8_t *bytes, size_t count) override;
    inline size_t write(const char *bytes, size_t count) { return write(reinterpret_cast<const uint8_t *>(bytes), count); }
    inline size_t write(const char *text) { return text ? write(reinterpret_cast<const uint8_t *>(text), strlen(text)) : 0; }
    inline size_t write(unsigned long value) { return write(static_cast<uint8_t>(value)); }
    inline size_t write(long value) { return write(static_cast<uint8_t>(value)); }
    inline size_t write(unsigned int value) { return write(static_cast<uint8_t>(value)); }
    inline size_t write(int value) { return write(static_cast<uint8_t>(value)); }
    operator bool() const { return true; }

  protected:
    uint8_t port_;
    uint32_t baud_ = 0;
};

// The port on the USB plug is the same thing to a sketch, whatever the chip calls it.
typedef HardwareSerial HWCDC;
typedef HardwareSerial USBCDC;

extern HardwareSerial Serial;
extern HardwareSerial Serial0;
extern HardwareSerial Serial1;
extern HardwareSerial Serial2;
#define USBSerial Serial

extern void serialEventRun(void) __attribute__((weak));

#endif
