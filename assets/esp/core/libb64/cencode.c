// Base64 written out, after RFC 4648: three bytes become four characters of six bits each.
#include "cencode.h"

static const char ALPHABET[] = "ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";

void base64_init_encodestate(base64_encodestate *state_in) {
    state_in->step = step_A;
    state_in->result = 0;
    state_in->stepcount = 0;
}

char base64_encode_value(char value_in) {
    if (value_in < 0 || value_in > 63) {
        return '=';
    }
    return ALPHABET[(int)value_in];
}

// `result` holds the bits of the bytes taken so far that have not been written yet, moved
// up to where they stand in the next character.
int base64_encode_block(const char *plaintext_in, int length_in, char *code_out, base64_encodestate *state_in) {
    const unsigned char *byte = (const unsigned char *)plaintext_in;
    const unsigned char *end = byte + length_in;
    char *out = code_out;
    unsigned char kept = (unsigned char)state_in->result;
    while (byte < end) {
        unsigned char now = *byte++;
        switch (state_in->step) {
        case step_A:
            *out++ = ALPHABET[now >> 2];
            kept = (unsigned char)((now & 0x03) << 4);
            state_in->step = step_B;
            break;
        case step_B:
            *out++ = ALPHABET[kept | (now >> 4)];
            kept = (unsigned char)((now & 0x0F) << 2);
            state_in->step = step_C;
            break;
        case step_C:
            *out++ = ALPHABET[kept | (now >> 6)];
            *out++ = ALPHABET[now & 0x3F];
            kept = 0;
            state_in->step = step_A;
            state_in->stepcount++;
            break;
        }
    }
    state_in->result = (char)kept;
    return (int)(out - code_out);
}

int base64_encode_blockend(char *code_out, base64_encodestate *state_in) {
    char *out = code_out;
    switch (state_in->step) {
    case step_B:
        *out++ = ALPHABET[(unsigned char)state_in->result];
        *out++ = '=';
        *out++ = '=';
        break;
    case step_C:
        *out++ = ALPHABET[(unsigned char)state_in->result];
        *out++ = '=';
        break;
    case step_A:
        break;
    }
    *out = 0;
    state_in->step = step_A;
    state_in->result = 0;
    return (int)(out - code_out);
}

int base64_encode_chars(const char *plaintext_in, int length_in, char *code_out) {
    base64_encodestate state;
    base64_init_encodestate(&state);
    int written = base64_encode_block(plaintext_in, length_in, code_out, &state);
    return written + base64_encode_blockend(code_out + written, &state);
}
