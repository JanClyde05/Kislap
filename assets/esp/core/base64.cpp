#include "base64.h"

extern "C" {
#include "libb64/cencode.h"
}

String base64::encode(const uint8_t *data, size_t length) {
    size_t size = base64_encode_expected_len(length) + 1;
    char *buffer = (char *)malloc(size);
    if (!buffer) {
        return String("-FAIL-");
    }
    base64_encode_chars((const char *)data, (int)length, buffer);
    String text(buffer);
    free(buffer);
    return text;
}

String base64::encode(const String &text) {
    return base64::encode((const uint8_t *)text.c_str(), text.length());
}
