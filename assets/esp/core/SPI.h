// The four-wire bus, SPI: a clock, a wire out, a wire in, and a wire that picks who is
// spoken to.
#ifndef _SPI_H_INCLUDED
#define _SPI_H_INCLUDED

#include <stdint.h>
#include <stdlib.h>

#define SPI_HAS_TRANSACTION
#define SPI_HAS_NOTUSINGINTERRUPT

#define SPI_MODE0 0
#define SPI_MODE1 1
#define SPI_MODE2 2
#define SPI_MODE3 3
#define SPI_LSBFIRST 0
#define SPI_MSBFIRST 1

#define SPI_CLOCK_DIV2 0x00101001
#define SPI_CLOCK_DIV4 0x00241001
#define SPI_CLOCK_DIV8 0x004c1001
#define SPI_CLOCK_DIV16 0x009c1001
#define SPI_CLOCK_DIV32 0x013c1001
#define SPI_CLOCK_DIV64 0x027c1001
#define SPI_CLOCK_DIV128 0x04fc1001

#define FSPI 0
#define HSPI 1
#define VSPI 0

class SPISettings {
  public:
    SPISettings() : clock_(1000000), bitOrder_(SPI_MSBFIRST), dataMode_(SPI_MODE0) {}
    SPISettings(uint32_t clock, uint8_t bitOrder, uint8_t dataMode) : clock_(clock), bitOrder_(bitOrder), dataMode_(dataMode) {}
    uint32_t clock_;
    uint8_t bitOrder_;
    uint8_t dataMode_;
};

class SPIClass {
  public:
    explicit SPIClass(uint8_t bus = FSPI) : bus_(bus) {}
    bool begin(int8_t sck = -1, int8_t miso = -1, int8_t mosi = -1, int8_t ss = -1);
    void end();

    void setHwCs(bool use) { (void)use; }
    void setSSInvert(bool invert) { (void)invert; }
    void setBitOrder(uint8_t bitOrder) { bitOrder_ = bitOrder; }
    void setDataMode(uint8_t dataMode) { mode_ = dataMode; }
    void setFrequency(uint32_t frequency) { hertz_ = frequency; }
    void setClockDivider(uint32_t divider);
    uint32_t getClockDivider() { return 0; }

    void beginTransaction(SPISettings settings);
    void endTransaction(void) {}
    void transfer(void *data, uint32_t size);
    uint8_t transfer(uint8_t data);
    uint16_t transfer16(uint16_t data);
    uint32_t transfer32(uint32_t data);
    void transferBytes(const uint8_t *data, uint8_t *out, uint32_t size);
    void transferBits(uint32_t data, uint32_t *out, uint8_t bits);

    void write(uint8_t data) { transfer(data); }
    void write16(uint16_t data) { transfer16(data); }
    void write32(uint32_t data) { transfer32(data); }
    void writeBytes(const uint8_t *data, uint32_t size) { transferBytes(data, nullptr, size); }
    void writePixels(const void *data, uint32_t size) { transferBytes(static_cast<const uint8_t *>(data), nullptr, size); }
    void writePattern(const uint8_t *data, uint8_t size, uint32_t repeat);

    int8_t pinSS() { return ss_; }

  private:
    uint8_t bus_;
    int8_t sck_ = -1, miso_ = -1, mosi_ = -1, ss_ = -1;
    uint32_t hertz_ = 1000000;
    uint8_t mode_ = SPI_MODE0;
    uint8_t bitOrder_ = SPI_MSBFIRST;
    bool begun_ = false;
};

extern SPIClass SPI;

#endif
