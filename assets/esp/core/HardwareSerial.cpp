#include "HardwareSerial.h"

#include "Arduino.h"

HardwareSerial Serial(0);
HardwareSerial Serial1(1);
HardwareSerial Serial2(2);
HardwareSerial Serial0(3);

void HardwareSerial::begin(unsigned long baud, uint32_t config, int8_t rxPin, int8_t txPin, bool invert, unsigned long timeout, uint8_t rxFifoFull) {
    (void)config;
    (void)invert;
    (void)timeout;
    (void)rxFifoFull;
    baud_ = baud;
    kislap_call(KISLAP_SERIAL_BEGIN, port_, (long)baud, rxPin, txPin, 0, 0);
}

void HardwareSerial::end(bool fullyTerminate) {
    (void)fullyTerminate;
    baud_ = 0;
    kislap_call(KISLAP_SERIAL_BEGIN, port_, 0, -1, -1, 0, 0);
}

void HardwareSerial::updateBaudRate(unsigned long baud) {
    baud_ = baud;
    kislap_call(KISLAP_SERIAL_BEGIN, port_, (long)baud, -2, -2, 0, 0);
}

bool HardwareSerial::setPins(int8_t rxPin, int8_t txPin, int8_t ctsPin, int8_t rtsPin) {
    (void)ctsPin;
    (void)rtsPin;
    kislap_call(KISLAP_SERIAL_BEGIN, port_, (long)baud_, rxPin, txPin, 0, 0);
    return true;
}

int HardwareSerial::available(void) {
    return (int)kislap_call(KISLAP_AVAILABLE, port_, 0, 0, 0, 0, 0);
}

int HardwareSerial::peek(void) {
    return (int)kislap_call(KISLAP_PEEK, port_, 0, 0, 0, 0, 0);
}

int HardwareSerial::read(void) {
    return (int)kislap_call(KISLAP_READ, port_, 0, 0, 0, 0, 0);
}

size_t HardwareSerial::read(uint8_t *buffer, size_t size) {
    size_t count = 0;
    while (count < size) {
        int c = read();
        if (c < 0) {
            break;
        }
        buffer[count++] = (uint8_t)c;
    }
    return count;
}

size_t HardwareSerial::readBytes(uint8_t *buffer, size_t length) {
    return Stream::readBytes(reinterpret_cast<char *>(buffer), length);
}

size_t HardwareSerial::write(uint8_t byte) {
    return (size_t)kislap_call(KISLAP_WRITE, port_, (long)&byte, 1, 0, 0, 0);
}

size_t HardwareSerial::write(const uint8_t *bytes, size_t count) {
    return (size_t)kislap_call(KISLAP_WRITE, port_, (long)bytes, (long)count, 0, 0, 0);
}
