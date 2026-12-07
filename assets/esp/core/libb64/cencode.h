// Base64, written out a block at a time: the names and the shapes of libb64, which the core
// of Espressif carries and which libraries (WebSockets among them) count on finding there.
// The code is Kislap's own, after RFC 4648. No line breaks are put into what is written.
#ifndef BASE64_CENCODE_H
#define BASE64_CENCODE_H

#define base64_encode_expected_len(n) ((((4 * (n)) / 3) + 3) & ~3)

#ifdef __cplusplus
extern "C" {
#endif

typedef enum {
    step_A,
    step_B,
    step_C
} base64_encodestep;

typedef struct {
    base64_encodestep step;
    char result;
    int stepcount;
} base64_encodestate;

void base64_init_encodestate(base64_encodestate *state_in);
char base64_encode_value(char value_in);
// Encodes `length_in` bytes; what is left over (one or two bytes) is kept in the state.
// Returns how many characters were written.
int base64_encode_block(const char *plaintext_in, int length_in, char *code_out, base64_encodestate *state_in);
// Writes what was left over, with its padding, and a zero after it that is not counted.
int base64_encode_blockend(char *code_out, base64_encodestate *state_in);
// All of it at once, with the zero at the end.
int base64_encode_chars(const char *plaintext_in, int length_in, char *code_out);

#ifdef __cplusplus
}
#endif

#endif
