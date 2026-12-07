#include "SPI.h"

#include "Arduino.h"

SPIClass SPI(FSPI);

static uint8_t reversed(uint8_t byte) {
    byte = (uint8_t)((byte & 0xF0) >> 4 | (byte & 0x0F) << 4);
    byte = (uint8_t)((byte & 0xCC) >> 2 | (byte & 0x33) << 2);
    return (uint8_t)((byte & 0xAA) >> 1 | (byte & 0x55) << 1);
}

bool SPIClass::begin(int8_t sck, int8_t miso, int8_t mosi, int8_t ss) {
    if (begun_) {
        return true;
    }
    auto usual = [](int which) { return (int8_t)kislap_call(KISLAP_CHIP_INFO, KISLAP_INFO_PIN + which, 0, 0, 0, 0, 0); };
    if (sck == -1 && miso == -1 && mosi == -1 && ss == -1) {
        sck = usual(KISLAP_PIN_SCK);
        miso = usual(KISLAP_PIN_MISO);
        mosi = usual(KISLAP_PIN_MOSI);
        ss = usual(KISLAP_PIN_SS);
    }
    sck_ = sck;
    miso_ = miso;
    mosi_ = mosi;
    ss_ = ss;
    kislap_call(KISLAP_SPI_BEGIN, sck, miso, mosi, bus_, 0, 0);
    begun_ = true;
    return true;
}

void SPIClass::end() {
    if (begun_) {
        kislap_call(KISLAP_SPI_END, bus_, 0, 0, 0, 0, 0);
        begun_ = false;
    }
}

void SPIClass::setClockDivider(uint32_t divider) {
    switch (divider) {
        case SPI_CLOCK_DIV2: hertz_ = 8000000; break;
        case SPI_CLOCK_DIV4: hertz_ = 4000000; break;
        case SPI_CLOCK_DIV8: hertz_ = 2000000; break;
        case SPI_CLOCK_DIV16: hertz_ = 1000000; break;
        case SPI_CLOCK_DIV32: hertz_ = 500000; break;
        case SPI_CLOCK_DIV64: hertz_ = 250000; break;
        default: hertz_ = 125000; break;
    }
}

void SPIClass::beginTransaction(SPISettings settings) {
    hertz_ = settings.clock_;
    bitOrder_ = settings.bitOrder_;
    mode_ = settings.dataMode_;
}

void SPIClass::transferBytes(const uint8_t *data, uint8_t *out, uint32_t size) {
    if (!size) {
        return;
    }
    if (bitOrder_ == SPI_MSBFIRST) {
        static const uint8_t ones[64] = {0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF,
                                         0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF,
                                         0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF};
        if (data) {
            kislap_call(KISLAP_SPI_TRANSFER, (long)data, (long)size, (long)out, (long)hertz_, mode_, bus_);
            return;
        }
        // Nothing to send: ones go out while what comes in is read.
        while (size) {
            uint32_t part = size > sizeof ones ? sizeof ones : size;
            kislap_call(KISLAP_SPI_TRANSFER, (long)ones, (long)part, (long)out, (long)hertz_, mode_, bus_);
            if (out) {
                out += part;
            }
            size -= part;
        }
        return;
    }
    for (uint32_t i = 0; i < size; ++i) {
        uint8_t byte = reversed(data ? data[i] : 0xFF);
        uint8_t back = 0;
        kislap_call(KISLAP_SPI_TRANSFER, (long)&byte, 1, (long)&back, (long)hertz_, mode_, bus_);
        if (out) {
            out[i] = reversed(back);
        }
    }
}

void SPIClass::transfer(void *data, uint32_t size) {
    transferBytes(static_cast<const uint8_t *>(data), static_cast<uint8_t *>(data), size);
}

uint8_t SPIClass::transfer(uint8_t data) {
    uint8_t back = 0;
    transferBytes(&data, &back, 1);
    return back;
}

uint16_t SPIClass::transfer16(uint16_t data) {
    uint8_t bytes[2];
    if (bitOrder_ == SPI_MSBFIRST) {
        bytes[0] = (uint8_t)(data >> 8);
        bytes[1] = (uint8_t)data;
        transferBytes(bytes, bytes, 2);
        return (uint16_t)(bytes[0] << 8 | bytes[1]);
    }
    bytes[0] = (uint8_t)data;
    bytes[1] = (uint8_t)(data >> 8);
    transferBytes(bytes, bytes, 2);
    return (uint16_t)(bytes[1] << 8 | bytes[0]);
}

uint32_t SPIClass::transfer32(uint32_t data) {
    uint8_t bytes[4];
    for (int i = 0; i < 4; ++i) {
        bytes[i] = (uint8_t)(bitOrder_ == SPI_MSBFIRST ? data >> (24 - 8 * i) : data >> (8 * i));
    }
    transferBytes(bytes, bytes, 4);
    uint32_t back = 0;
    for (int i = 0; i < 4; ++i) {
        back |= (uint32_t)bytes[i] << (bitOrder_ == SPI_MSBFIRST ? 24 - 8 * i : 8 * i);
    }
    return back;
}

void SPIClass::transferBits(uint32_t data, uint32_t *out, uint8_t bits) {
    uint32_t back = 0;
    for (int8_t left = (int8_t)bits; left > 0; left -= 8) {
        uint8_t byte = (uint8_t)(data >> (left > 8 ? left - 8 : 0));
        back = back << 8 | transfer(byte);
    }
    if (out) {
        *out = back;
    }
}

void SPIClass::writePattern(const uint8_t *data, uint8_t size, uint32_t repeat) {
    while (repeat--) {
        transferBytes(data, nullptr, size);
    }
}
