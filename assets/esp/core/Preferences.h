// `Preferences`: what a sketch wants kept when the board loses its power: names and values,
// in a namespace of its own. The chip of Kislap keeps them with the circuit.
#ifndef KISLAP_PREFERENCES_H
#define KISLAP_PREFERENCES_H

#include "Arduino.h"

typedef enum { PT_I8, PT_U8, PT_I16, PT_U16, PT_I32, PT_U32, PT_I64, PT_U64, PT_STR, PT_BLOB, PT_INVALID } PreferenceType;

class Preferences {
  public:
    Preferences() {}
    ~Preferences() { end(); }

    bool begin(const char *name, bool readOnly = false, const char *partition_label = nullptr);
    void end();
    bool clear();
    bool remove(const char *key);

    size_t putChar(const char *key, int8_t value) { return put(key, &value, sizeof value); }
    size_t putUChar(const char *key, uint8_t value) { return put(key, &value, sizeof value); }
    size_t putShort(const char *key, int16_t value) { return put(key, &value, sizeof value); }
    size_t putUShort(const char *key, uint16_t value) { return put(key, &value, sizeof value); }
    size_t putInt(const char *key, int32_t value) { return put(key, &value, sizeof value); }
    size_t putUInt(const char *key, uint32_t value) { return put(key, &value, sizeof value); }
    size_t putLong(const char *key, int32_t value) { return put(key, &value, sizeof value); }
    size_t putULong(const char *key, uint32_t value) { return put(key, &value, sizeof value); }
    size_t putLong64(const char *key, int64_t value) { return put(key, &value, sizeof value); }
    size_t putULong64(const char *key, uint64_t value) { return put(key, &value, sizeof value); }
    size_t putFloat(const char *key, float value) { return put(key, &value, sizeof value); }
    size_t putDouble(const char *key, double value) { return put(key, &value, sizeof value); }
    size_t putBool(const char *key, bool value) { return putUChar(key, value ? 1 : 0); }
    size_t putString(const char *key, const char *value);
    size_t putString(const char *key, String value) { return putString(key, value.c_str()); }
    size_t putBytes(const char *key, const void *value, size_t len) { return put(key, value, len); }

    bool isKey(const char *key);
    PreferenceType getType(const char *key);
    int8_t getChar(const char *key, int8_t fallback = 0) { return get(key, fallback); }
    uint8_t getUChar(const char *key, uint8_t fallback = 0) { return get(key, fallback); }
    int16_t getShort(const char *key, int16_t fallback = 0) { return get(key, fallback); }
    uint16_t getUShort(const char *key, uint16_t fallback = 0) { return get(key, fallback); }
    int32_t getInt(const char *key, int32_t fallback = 0) { return get(key, fallback); }
    uint32_t getUInt(const char *key, uint32_t fallback = 0) { return get(key, fallback); }
    int32_t getLong(const char *key, int32_t fallback = 0) { return get(key, fallback); }
    uint32_t getULong(const char *key, uint32_t fallback = 0) { return get(key, fallback); }
    int64_t getLong64(const char *key, int64_t fallback = 0) { return get(key, fallback); }
    uint64_t getULong64(const char *key, uint64_t fallback = 0) { return get(key, fallback); }
    float getFloat(const char *key, float fallback = NAN) { return get(key, fallback); }
    double getDouble(const char *key, double fallback = NAN) { return get(key, fallback); }
    bool getBool(const char *key, bool fallback = false) { return getUChar(key, fallback ? 1 : 0) != 0; }
    size_t getString(const char *key, char *value, size_t maxLen);
    String getString(const char *key, String fallback = String());
    size_t getBytesLength(const char *key);
    size_t getBytes(const char *key, void *buf, size_t maxLen);
    size_t freeEntries() { return 500; }

  private:
    char name_[16] = {0};
    bool started_ = false;
    bool read_only_ = false;

    size_t put(const char *key, const void *value, size_t length);
    long fetch(const char *key, void *into, size_t room);
    template <typename T> T get(const char *key, T fallback) {
        T value;
        return fetch(key, &value, sizeof value) == static_cast<long>(sizeof value) ? value : fallback;
    }
};

#endif
