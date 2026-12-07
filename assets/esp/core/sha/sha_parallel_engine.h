// The digests the chip works out in its own hardware, by the names Espressif's framework
// gives them. Here they are worked out by plain C, in esp_sha.c: SHA-1 and SHA-256.
#ifndef KISLAP_SHA_PARALLEL_ENGINE_H
#define KISLAP_SHA_PARALLEL_ENGINE_H

#include <stddef.h>

#ifdef __cplusplus
extern "C" {
#endif

typedef enum {
    SHA1 = 0,
    SHA2_256,
    SHA2_384,
    SHA2_512,
    SHA_INVALID = -1,
} esp_sha_type;

// The digest of `ilen` bytes at `input`, written to `output`: 20 bytes for SHA1, 32 for
// SHA2_256. The two longer ones are not worked out here: their output is left as it was.
void esp_sha(esp_sha_type sha_type, const unsigned char *input, size_t ilen, unsigned char *output);

#ifdef __cplusplus
}
#endif

#endif
