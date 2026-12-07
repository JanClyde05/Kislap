#include "Preferences.h"

bool Preferences::begin(const char *name, bool readOnly, const char *partition_label) {
    (void)partition_label;
    if (started_ || !name || !*name || strlen(name) > 15) {
        return false;
    }
    strncpy(name_, name, sizeof name_ - 1);
    read_only_ = readOnly;
    started_ = true;
    return true;
}

void Preferences::end() {
    started_ = false;
}

bool Preferences::clear() {
    if (!started_ || read_only_) {
        return false;
    }
    kislap_call(KISLAP_NVS_ERASE, (long)name_, 0, 0, 0, 0, 0);
    return true;
}

bool Preferences::remove(const char *key) {
    if (!started_ || read_only_ || !key) {
        return false;
    }
    return kislap_call(KISLAP_NVS_ERASE, (long)name_, (long)key, 0, 0, 0, 0) > 0;
}

size_t Preferences::put(const char *key, const void *value, size_t length) {
    // A name is fifteen letters at the most, as on the chip.
    if (!started_ || read_only_ || !key || !*key || strlen(key) > 15 || !value) {
        return 0;
    }
    kislap_call(KISLAP_NVS_SET, (long)name_, (long)key, (long)value, (long)length, 0, 0);
    return length;
}

long Preferences::fetch(const char *key, void *into, size_t room) {
    if (!started_ || !key) {
        return -1;
    }
    return kislap_call(KISLAP_NVS_GET, (long)name_, (long)key, (long)into, (long)room, 0, 0);
}

size_t Preferences::putString(const char *key, const char *value) {
    if (!value) {
        return 0;
    }
    // With the zero that ends it, so that an empty text is still a text that is there.
    size_t length = strlen(value);
    return put(key, value, length + 1) ? length : 0;
}

bool Preferences::isKey(const char *key) {
    return fetch(key, nullptr, 0) >= 0;
}

PreferenceType Preferences::getType(const char *key) {
    long length = fetch(key, nullptr, 0);
    switch (length) {
        case 1: return PT_U8;
        case 2: return PT_U16;
        case 4: return PT_U32;
        case 8: return PT_U64;
        default: return length < 0 ? PT_INVALID : PT_BLOB;
    }
}

size_t Preferences::getString(const char *key, char *value, size_t maxLen) {
    if (!value || !maxLen) {
        return 0;
    }
    long length = fetch(key, nullptr, 0);
    if (length <= 0 || static_cast<size_t>(length) > maxLen) {
        return 0;
    }
    fetch(key, value, maxLen);
    value[length - 1] = 0;
    return static_cast<size_t>(length);
}

String Preferences::getString(const char *key, String fallback) {
    long length = fetch(key, nullptr, 0);
    if (length <= 0) {
        return fallback;
    }
    char *text = static_cast<char *>(malloc(static_cast<size_t>(length) + 1));
    if (!text) {
        return fallback;
    }
    fetch(key, text, static_cast<size_t>(length));
    text[length] = 0;
    String out(text);
    free(text);
    return out;
}

size_t Preferences::getBytesLength(const char *key) {
    long length = fetch(key, nullptr, 0);
    return length < 0 ? 0 : static_cast<size_t>(length);
}

size_t Preferences::getBytes(const char *key, void *buf, size_t maxLen) {
    long length = fetch(key, nullptr, 0);
    if (length <= 0 || !buf || static_cast<size_t>(length) > maxLen) {
        return 0;
    }
    fetch(key, buf, maxLen);
    return static_cast<size_t>(length);
}
