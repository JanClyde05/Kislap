// Base64 read back a block at a time: the names and the shapes of libb64. See cencode.h.
#ifndef BASE64_CDECODE_H
#define BASE64_CDECODE_H

#define base64_decode_expected_len(n) (((n) * 3) / 4)

#ifdef __cplusplus
extern "C" {
#endif

typedef enum {
    step_a,
    step_b,
    step_c,
    step_d
} base64_decodestep;

typedef struct {
    base64_decodestep step;
    char plainchar;
} base64_decodestate;

void base64_init_decodestate(base64_decodestate *state_in);
// The six bits a character stands for; -1 for one that is not of the alphabet, -2 for the
// padding.
int base64_decode_value(char value_in);
// Decodes `length_in` characters; returns how many bytes were written.
int base64_decode_block(const char *code_in, const int length_in, char *plaintext_out, base64_decodestate *state_in);
// All of it at once, with a zero after it that is not counted.
int base64_decode_chars(const char *code_in, const int length_in, char *plaintext_out);

#ifdef __cplusplus
}
#endif

#endif
