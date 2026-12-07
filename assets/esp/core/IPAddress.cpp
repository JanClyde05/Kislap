#include "IPAddress.h"

#include "Print.h"

const IPAddress INADDR_NONE(0, 0, 0, 0);

bool IPAddress::fromString(const char *text) {
    uint8_t parts[4] = {0, 0, 0, 0};
    int part = 0, value = -1;
    for (const char *at = text; at && *at; ++at) {
        if (*at >= '0' && *at <= '9') {
            value = (value < 0 ? 0 : value * 10) + (*at - '0');
            if (value > 255) {
                return false;
            }
        } else if (*at == '.' && value >= 0 && part < 3) {
            parts[part++] = (uint8_t)value;
            value = -1;
        } else {
            return false;
        }
    }
    if (part != 3 || value < 0) {
        return false;
    }
    parts[3] = (uint8_t)value;
    memcpy(bytes_, parts, 4);
    return true;
}

size_t IPAddress::printTo(Print &to) const {
    size_t count = 0;
    for (int i = 0; i < 4; ++i) {
        if (i) {
            count += to.print('.');
        }
        count += to.print(bytes_[i], DEC);
    }
    return count;
}

String IPAddress::toString() const {
    char text[16];
    snprintf(text, sizeof text, "%u.%u.%u.%u", bytes_[0], bytes_[1], bytes_[2], bytes_[3]);
    return String(text);
}
