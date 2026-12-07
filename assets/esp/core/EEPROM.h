// `EEPROM`: a row of bytes that is kept when the board loses its power, as the first
// Arduinos have it. On this family it is a copy in memory that commit() writes away.
#ifndef KISLAP_EEPROM_H
#define KISLAP_EEPROM_H

#include "Arduino.h"

class EEPROMClass {
  public:
    EEPROMClass() {}
    ~EEPROMClass() { free(data_); }

    bool begin(size_t size);
    uint8_t read(int address);
    void write(int address, uint8_t value);
    void update(int address, uint8_t value) { write(address, value); }
    uint16_t length() { return static_cast<uint16_t>(size_); }
    bool commit();
    void end();
    uint8_t *getDataPtr() {
        dirty_ = true;
        return data_;
    }

    template <typename T> T &get(int address, T &value) {
        if (data_ && address >= 0 && static_cast<size_t>(address) + sizeof(T) <= size_) {
            memcpy(reinterpret_cast<uint8_t *>(&value), data_ + address, sizeof(T));
        }
        return value;
    }
    template <typename T> const T &put(int address, const T &value) {
        if (data_ && address >= 0 && static_cast<size_t>(address) + sizeof(T) <= size_) {
            memcpy(data_ + address, reinterpret_cast<const uint8_t *>(&value), sizeof(T));
            dirty_ = true;
        }
        return value;
    }

    uint8_t readByte(int address) { return read(address); }
    int8_t readChar(int address) { return static_cast<int8_t>(read(address)); }
    uint8_t readUChar(int address) { return read(address); }
    int16_t readShort(int address) { return typed<int16_t>(address); }
    uint16_t readUShort(int address) { return typed<uint16_t>(address); }
    int32_t readInt(int address) { return typed<int32_t>(address); }
    uint32_t readUInt(int address) { return typed<uint32_t>(address); }
    int32_t readLong(int address) { return typed<int32_t>(address); }
    uint32_t readULong(int address) { return typed<uint32_t>(address); }
    float readFloat(int address) { return typed<float>(address); }
    double readDouble(int address) { return typed<double>(address); }
    bool readBool(int address) { return read(address) != 0; }
    String readString(int address);
    size_t readBytes(int address, void *value, size_t maxLen);

    size_t writeByte(int address, uint8_t value) { return store(address, value); }
    size_t writeChar(int address, int8_t value) { return store(address, value); }
    size_t writeUChar(int address, uint8_t value) { return store(address, value); }
    size_t writeShort(int address, int16_t value) { return store(address, value); }
    size_t writeUShort(int address, uint16_t value) { return store(address, value); }
    size_t writeInt(int address, int32_t value) { return store(address, value); }
    size_t writeUInt(int address, uint32_t value) { return store(address, value); }
    size_t writeLong(int address, int32_t value) { return store(address, value); }
    size_t writeULong(int address, uint32_t value) { return store(address, value); }
    size_t writeFloat(int address, float value) { return store(address, value); }
    size_t writeDouble(int address, double value) { return store(address, value); }
    size_t writeBool(int address, bool value) { return store(address, static_cast<uint8_t>(value ? 1 : 0)); }
    size_t writeString(int address, const char *value);
    size_t writeString(int address, String value) { return writeString(address, value.c_str()); }
    size_t writeBytes(int address, const void *value, size_t len);

    uint8_t operator[](int address) { return read(address); }

  private:
    uint8_t *data_ = nullptr;
    size_t size_ = 0;
    bool dirty_ = false;

    template <typename T> T typed(int address) {
        T value = T();
        return get(address, value);
    }
    template <typename T> size_t store(int address, T value) {
        put(address, value);
        return sizeof(T);
    }
};

extern EEPROMClass EEPROM;

#endif
