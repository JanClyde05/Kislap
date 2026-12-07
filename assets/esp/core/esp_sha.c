// SHA-1 and SHA-256, as the standard (FIPS 180-4) sets them out: what the chip does in its
// own hardware, done here by plain C.
#include <stdint.h>
#include <string.h>

#include "sha/sha_parallel_engine.h"

static uint32_t turn_left(uint32_t value, unsigned bits) {
    return (value << bits) | (value >> (32 - bits));
}

static uint32_t turn_right(uint32_t value, unsigned bits) {
    return (value >> bits) | (value << (32 - bits));
}

static uint32_t word_at(const unsigned char *bytes) {
    return ((uint32_t)bytes[0] << 24) | ((uint32_t)bytes[1] << 16) | ((uint32_t)bytes[2] << 8) | (uint32_t)bytes[3];
}

static void word_to(unsigned char *bytes, uint32_t word) {
    bytes[0] = (unsigned char)(word >> 24);
    bytes[1] = (unsigned char)(word >> 16);
    bytes[2] = (unsigned char)(word >> 8);
    bytes[3] = (unsigned char)word;
}

static void sha1_block(uint32_t state[5], const unsigned char block[64]) {
    uint32_t w[80];
    for (int t = 0; t < 16; t++) {
        w[t] = word_at(block + 4 * t);
    }
    for (int t = 16; t < 80; t++) {
        w[t] = turn_left(w[t - 3] ^ w[t - 8] ^ w[t - 14] ^ w[t - 16], 1);
    }
    uint32_t a = state[0], b = state[1], c = state[2], d = state[3], e = state[4];
    for (int t = 0; t < 80; t++) {
        uint32_t f, k;
        if (t < 20) {
            f = (b & c) | (~b & d);
            k = 0x5A827999u;
        } else if (t < 40) {
            f = b ^ c ^ d;
            k = 0x6ED9EBA1u;
        } else if (t < 60) {
            f = (b & c) | (b & d) | (c & d);
            k = 0x8F1BBCDCu;
        } else {
            f = b ^ c ^ d;
            k = 0xCA62C1D6u;
        }
        uint32_t next = turn_left(a, 5) + f + e + k + w[t];
        e = d;
        d = c;
        c = turn_left(b, 30);
        b = a;
        a = next;
    }
    state[0] += a;
    state[1] += b;
    state[2] += c;
    state[3] += d;
    state[4] += e;
}

static const uint32_t SHA256_K[64] = {
    0x428a2f98u, 0x71374491u, 0xb5c0fbcfu, 0xe9b5dba5u, 0x3956c25bu, 0x59f111f1u, 0x923f82a4u, 0xab1c5ed5u,
    0xd807aa98u, 0x12835b01u, 0x243185beu, 0x550c7dc3u, 0x72be5d74u, 0x80deb1feu, 0x9bdc06a7u, 0xc19bf174u,
    0xe49b69c1u, 0xefbe4786u, 0x0fc19dc6u, 0x240ca1ccu, 0x2de92c6fu, 0x4a7484aau, 0x5cb0a9dcu, 0x76f988dau,
    0x983e5152u, 0xa831c66du, 0xb00327c8u, 0xbf597fc7u, 0xc6e00bf3u, 0xd5a79147u, 0x06ca6351u, 0x14292967u,
    0x27b70a85u, 0x2e1b2138u, 0x4d2c6dfcu, 0x53380d13u, 0x650a7354u, 0x766a0abbu, 0x81c2c92eu, 0x92722c85u,
    0xa2bfe8a1u, 0xa81a664bu, 0xc24b8b70u, 0xc76c51a3u, 0xd192e819u, 0xd6990624u, 0xf40e3585u, 0x106aa070u,
    0x19a4c116u, 0x1e376c08u, 0x2748774cu, 0x34b0bcb5u, 0x391c0cb3u, 0x4ed8aa4au, 0x5b9cca4fu, 0x682e6ff3u,
    0x748f82eeu, 0x78a5636fu, 0x84c87814u, 0x8cc70208u, 0x90befffau, 0xa4506cebu, 0xbef9a3f7u, 0xc67178f2u,
};

static void sha256_block(uint32_t state[8], const unsigned char block[64]) {
    uint32_t w[64];
    for (int t = 0; t < 16; t++) {
        w[t] = word_at(block + 4 * t);
    }
    for (int t = 16; t < 64; t++) {
        uint32_t s0 = turn_right(w[t - 15], 7) ^ turn_right(w[t - 15], 18) ^ (w[t - 15] >> 3);
        uint32_t s1 = turn_right(w[t - 2], 17) ^ turn_right(w[t - 2], 19) ^ (w[t - 2] >> 10);
        w[t] = w[t - 16] + s0 + w[t - 7] + s1;
    }
    uint32_t a = state[0], b = state[1], c = state[2], d = state[3];
    uint32_t e = state[4], f = state[5], g = state[6], h = state[7];
    for (int t = 0; t < 64; t++) {
        uint32_t s1 = turn_right(e, 6) ^ turn_right(e, 11) ^ turn_right(e, 25);
        uint32_t choice = (e & f) ^ (~e & g);
        uint32_t first = h + s1 + choice + SHA256_K[t] + w[t];
        uint32_t s0 = turn_right(a, 2) ^ turn_right(a, 13) ^ turn_right(a, 22);
        uint32_t majority = (a & b) ^ (a & c) ^ (b & c);
        uint32_t second = s0 + majority;
        h = g;
        g = f;
        f = e;
        e = d + first;
        d = c;
        c = b;
        b = a;
        a = first + second;
    }
    state[0] += a;
    state[1] += b;
    state[2] += c;
    state[3] += d;
    state[4] += e;
    state[5] += f;
    state[6] += g;
    state[7] += h;
}

// Both digests take the message in blocks of 64 bytes, the last one padded with a one bit,
// zeros, and the length of the message in bits.
static void digest(void (*block)(uint32_t *, const unsigned char *), uint32_t *state, const unsigned char *input, size_t length) {
    size_t done = 0;
    while (length - done >= 64) {
        block(state, input + done);
        done += 64;
    }
    unsigned char last[128];
    size_t rest = length - done;
    memset(last, 0, sizeof(last));
    if (rest > 0) {
        memcpy(last, input + done, rest);
    }
    last[rest] = 0x80;
    size_t padded = rest < 56 ? 64 : 128;
    uint64_t bits = (uint64_t)length * 8u;
    for (int index = 0; index < 8; index++) {
        last[padded - 1 - index] = (unsigned char)(bits >> (8 * index));
    }
    block(state, last);
    if (padded == 128) {
        block(state, last + 64);
    }
}

void esp_sha(esp_sha_type sha_type, const unsigned char *input, size_t ilen, unsigned char *output) {
    static const unsigned char nothing[1] = {0};
    if (input == 0) {
        input = nothing;
        ilen = 0;
    }
    if (sha_type == SHA1) {
        uint32_t state[5] = {0x67452301u, 0xEFCDAB89u, 0x98BADCFEu, 0x10325476u, 0xC3D2E1F0u};
        digest(sha1_block, state, input, ilen);
        for (int index = 0; index < 5; index++) {
            word_to(output + 4 * index, state[index]);
        }
    } else if (sha_type == SHA2_256) {
        uint32_t state[8] = {0x6a09e667u, 0xbb67ae85u, 0x3c6ef372u, 0xa54ff53au, 0x510e527fu, 0x9b05688cu, 0x1f83d9abu, 0x5be0cd19u};
        digest(sha256_block, state, input, ilen);
        for (int index = 0; index < 8; index++) {
            word_to(output + 4 * index, state[index]);
        }
    }
}
