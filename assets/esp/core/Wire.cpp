#include "Wire.h"

#include "Arduino.h"

TwoWire Wire(0);
TwoWire Wire1(1);

TwoWire::TwoWire(uint8_t bus) : bus_(bus & 1) {}

TwoWire::~TwoWire() {
    end();
    free(rx_);
    free(tx_);
}

bool TwoWire::buffers() {
    if (!rx_) {
        rx_ = static_cast<uint8_t *>(malloc(size_));
    }
    if (!tx_) {
        tx_ = static_cast<uint8_t *>(malloc(size_));
    }
    return rx_ && tx_;
}

bool TwoWire::setPins(int sda, int scl) {
    if (begun_) {
        return false;
    }
    sda_ = sda;
    scl_ = scl;
    return true;
}

bool TwoWire::begin(int sda, int scl, uint32_t frequency) {
    if (begun_) {
        return true;
    }
    if (sda < 0) {
        sda = sda_ >= 0 ? sda_ : (int)kislap_call(KISLAP_CHIP_INFO, KISLAP_INFO_PIN + KISLAP_PIN_SDA, bus_, 0, 0, 0, 0);
    }
    if (scl < 0) {
        scl = scl_ >= 0 ? scl_ : (int)kislap_call(KISLAP_CHIP_INFO, KISLAP_INFO_PIN + KISLAP_PIN_SCL, bus_, 0, 0, 0, 0);
    }
    if (frequency == 0) {
        frequency = 100000;
    }
    if (!buffers()) {
        return false;
    }
    if (!kislap_call(KISLAP_I2C_BEGIN, bus_, sda, scl, (long)frequency, 0, 0)) {
        return false;
    }
    sda_ = sda;
    scl_ = scl;
    hertz_ = frequency;
    begun_ = true;
    rxLength_ = rxIndex_ = txLength_ = 0;
    held_ = false;
    return true;
}

bool TwoWire::end() {
    if (begun_) {
        kislap_call(KISLAP_I2C_END, bus_, 0, 0, 0, 0, 0);
        begun_ = false;
    }
    return true;
}

size_t TwoWire::setBufferSize(size_t size) {
    if (size < 32) {
        size = 32;
    }
    if (size == size_ && rx_ && tx_) {
        return size;
    }
    free(rx_);
    free(tx_);
    rx_ = tx_ = nullptr;
    size_ = size;
    rxLength_ = rxIndex_ = txLength_ = 0;
    return buffers() ? size : 0;
}

bool TwoWire::setClock(uint32_t frequency) {
    hertz_ = frequency;
    if (begun_) {
        kislap_call(KISLAP_I2C_BEGIN, bus_, sda_, scl_, (long)frequency, 0, 0);
    }
    return true;
}

long TwoWire::transfer(uint16_t address, const uint8_t *out, size_t outLength, uint8_t *in, size_t inLength, long *got) {
    // The bus, with how long to wait for a wire that is stuck, in the same number.
    long bus = bus_ | ((long)timeout_ << 8);
    return kislap_call2(KISLAP_I2C_TRANSFER, bus, address, (long)out, (long)outLength, (long)in, (long)inLength, got);
}

void TwoWire::beginTransmission(uint16_t address) {
    txAddress_ = address;
    txLength_ = 0;
    held_ = false;
}

uint8_t TwoWire::endTransmission(bool sendStop) {
    if (!begun_ || !buffers()) {
        return 4;
    }
    if (!sendStop) {
        // Nothing goes out yet: the chip sends it together with the read that comes next.
        held_ = true;
        return 0;
    }
    long got = 0;
    long result = transfer(txAddress_, tx_, txLength_, nullptr, 0, &got);
    txLength_ = 0;
    held_ = false;
    return (uint8_t)result;
}

size_t TwoWire::requestFrom(uint16_t address, size_t size, bool sendStop) {
    (void)sendStop;
    rxIndex_ = rxLength_ = 0;
    if (!begun_ || !buffers()) {
        return 0;
    }
    if (size > size_) {
        size = size_;
    }
    long got = 0;
    long result;
    if (held_ && txAddress_ == address) {
        result = transfer(address, tx_, txLength_, rx_, size, &got);
    } else {
        result = transfer(address, nullptr, 0, rx_, size, &got);
    }
    held_ = false;
    txLength_ = 0;
    if (result != 0) {
        return 0;
    }
    rxLength_ = (size_t)got;
    return rxLength_;
}

size_t TwoWire::write(uint8_t byte) {
    if (!tx_ || txLength_ >= size_) {
        return 0;
    }
    tx_[txLength_++] = byte;
    return 1;
}

size_t TwoWire::write(const uint8_t *bytes, size_t count) {
    size_t written = 0;
    while (written < count && write(bytes[written])) {
        ++written;
    }
    return written;
}

int TwoWire::available(void) {
    return (int)(rxLength_ - rxIndex_);
}

int TwoWire::read(void) {
    return rxIndex_ < rxLength_ ? rx_[rxIndex_++] : -1;
}

int TwoWire::peek(void) {
    return rxIndex_ < rxLength_ ? rx_[rxIndex_] : -1;
}

void TwoWire::flush(void) {
    rxIndex_ = rxLength_ = 0;
    txLength_ = 0;
}
