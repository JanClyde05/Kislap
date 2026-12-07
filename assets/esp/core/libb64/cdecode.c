// Base64 read back, after RFC 4648: four characters of six bits each become three bytes.
// What is not of the alphabet (a line break, a space) is passed over; the padding ends it.
#include "cdecode.h"

void base64_init_decodestate(base64_decodestate *state_in) {
    state_in->step = step_a;
    state_in->plainchar = 0;
}

int base64_decode_value(char value_in) {
    if (value_in >= 'A' && value_in <= 'Z') {
        return value_in - 'A';
    }
    if (value_in >= 'a' && value_in <= 'z') {
        return value_in - 'a' + 26;
    }
    if (value_in >= '0' && value_in <= '9') {
        return value_in - '0' + 52;
    }
    if (value_in == '+' || value_in == '-') {
        return 62;
    }
    if (value_in == '/' || value_in == '_') {
        return 63;
    }
    if (value_in == '=') {
        return -2;
    }
    return -1;
}

// `plainchar` holds the bits of the byte that is being put together.
int base64_decode_block(const char *code_in, const int length_in, char *plaintext_out, base64_decodestate *state_in) {
    const char *code = code_in;
    const char *end = code_in + length_in;
    char *out = plaintext_out;
    unsigned char kept = (unsigned char)state_in->plainchar;
    while (code < end) {
        int six = base64_decode_value(*code++);
        if (six == -2) {
            break;
        }
        if (six < 0) {
            continue;
        }
        switch (state_in->step) {
        case step_a:
            kept = (unsigned char)(six << 2);
            state_in->step = step_b;
            break;
        case step_b:
            *out++ = (char)(kept | (six >> 4));
            kept = (unsigned char)((six & 0x0F) << 4);
            state_in->step = step_c;
            break;
        case step_c:
            *out++ = (char)(kept | (six >> 2));
            kept = (unsigned char)((six & 0x03) << 6);
            state_in->step = step_d;
            break;
        case step_d:
            *out++ = (char)(kept | six);
            kept = 0;
            state_in->step = step_a;
            break;
        }
    }
    state_in->plainchar = (char)kept;
    return (int)(out - plaintext_out);
}

int base64_decode_chars(const char *code_in, const int length_in, char *plaintext_out) {
    base64_decodestate state;
    base64_init_decodestate(&state);
    int written = base64_decode_block(code_in, length_in, plaintext_out, &state);
    plaintext_out[written] = 0;
    return written;
}
