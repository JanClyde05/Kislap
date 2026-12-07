#include "EEPROM.h"

bool EEPROMClass::begin(size_t size) {
    if (!size || size > 65536) {
        return false;
    }
    free(data_);
    data_ = static_cast<uint8_t *>(malloc(size));
    if (!data_) {
        size_ = 0;
        return false;
    }
    size_ = size;
    // A chip that was never written reads as all ones.
    memset(data_, 0xFF, size_);
    kislap_call(KISLAP_NVS_GET, (long)"eeprom", (long)"eeprom", (long)data_, (long)size_, 0, 0);
    dirty_ = false;
    return true;
}

uint8_t EEPROMClass::read(int address) {
    return data_ && address >= 0 && static_cast<size_t>(address) < size_ ? data_[address] : 0;
}

void EEPROMClass::write(int address, uint8_t value) {
    if (data_ && address >= 0 && static_cast<size_t>(address) < size_ && data_[address] != value) {
        data_[address] = value;
        dirty_ = true;
    }
}

bool EEPROMClass::commit() {
    if (!data_) {
        return false;
    }
    if (dirty_) {
        kislap_call(KISLAP_NVS_SET, (long)"eeprom", (long)"eeprom", (long)data_, (long)size_, 0, 0);
        dirty_ = false;
    }
    return true;
}

void EEPROMClass::end() {
    commit();
    free(data_);
    data_ = nullptr;
    size_ = 0;
}

String EEPROMClass::readString(int address) {
    String out;
    while (data_ && address >= 0 && static_cast<size_t>(address) < size_ && data_[address] != 0 && data_[address] != 0xFF) {
        out += static_cast<char>(data_[address++]);
    }
    return out;
}

size_t EEPROMClass::readBytes(int address, void *value, size_t maxLen) {
    if (!data_ || !value || address < 0 || static_cast<size_t>(address) + maxLen > size_) {
        return 0;
    }
    memcpy(value, data_ + address, maxLen);
    return maxLen;
}

size_t EEPROMClass::writeString(int address, const char *value) {
    if (!value) {
        return 0;
    }
    size_t length = strlen(value);
    return writeBytes(address, value, length + 1) ? length : 0;
}

size_t EEPROMClass::writeBytes(int address, const void *value, size_t len) {
    if (!data_ || !value || address < 0 || static_cast<size_t>(address) + len > size_) {
        return 0;
    }
    memcpy(data_ + address, value, len);
    dirty_ = true;
    return len;
}

EEPROMClass EEPROM;
