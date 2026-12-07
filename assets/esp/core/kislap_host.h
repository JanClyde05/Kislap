// What a sketch asks of the chip it runs on. On Kislap's ESP32 every such request is one
// instruction, `ecall`, with the number of the request in a7: the chip itself answers it.
// The numbers are the same list as in crates/kislap-esp/src/machine.rs.
#ifndef KISLAP_HOST_H
#define KISLAP_HOST_H

#include <stddef.h>
#include <stdint.h>

#ifdef __cplusplus
extern "C" {
#endif

enum {
    KISLAP_EXIT = 1,
    KISLAP_WRITE = 2,
    KISLAP_AVAILABLE = 3,
    KISLAP_READ = 4,
    KISLAP_PEEK = 5,
    KISLAP_SBRK = 6,
    KISLAP_SERIAL_BEGIN = 7,
    KISLAP_ABORT = 8,
    KISLAP_HEAP_LEFT = 9,
    KISLAP_MICROS = 10,
    KISLAP_SLEEP_UNTIL = 11,
    KISLAP_YIELD = 12,
    KISLAP_IRQ_NEXT = 13,
    KISLAP_LOOP_DONE = 14,
    KISLAP_PIN_MODE = 20,
    KISLAP_PIN_WRITE = 21,
    KISLAP_PIN_READ = 22,
    KISLAP_ADC_READ = 23,
    KISLAP_ADC_SET = 24,
    KISLAP_PWM_ATTACH = 25,
    KISLAP_PWM_WRITE = 26,
    KISLAP_PWM_DETACH = 27,
    KISLAP_PWM_READ = 28,
    KISLAP_IRQ_ATTACH = 29,
    KISLAP_IRQ_DETACH = 30,
    KISLAP_PULSE_IN = 31,
    KISLAP_DAC_WRITE = 32,
    KISLAP_RGB_WRITE = 33,
    KISLAP_TIMER_CREATE = 40,
    KISLAP_TIMER_START = 41,
    KISLAP_TIMER_STOP = 42,
    KISLAP_TIMER_DELETE = 43,
    KISLAP_I2C_BEGIN = 50,
    KISLAP_I2C_TRANSFER = 51,
    KISLAP_I2C_END = 52,
    KISLAP_SPI_BEGIN = 55,
    KISLAP_SPI_TRANSFER = 56,
    KISLAP_SPI_END = 57,
    KISLAP_CHIP_INFO = 60,
    KISLAP_RESTART = 61,
    KISLAP_RANDOM = 62,
    KISLAP_NVS_GET = 70,
    KISLAP_NVS_SET = 71,
    KISLAP_NVS_ERASE = 72,
    KISLAP_TASK_CREATE = 75,
    KISLAP_TASK_DELETE = 76,
    KISLAP_TASK_CURRENT = 77,
    KISLAP_TASK_NOTIFY = 78,
    KISLAP_TASK_WAIT = 79,
    KISLAP_RADIO = 80,
};

// What KISLAP_RADIO can be asked: the same list as `ask` in crates/kislap-esp/src/air.rs.
enum {
    KISLAP_RADIO_ROUTINE = 1,
    KISLAP_RADIO_NEWS = 2,
    KISLAP_RADIO_CLOCK = 3,
    KISLAP_WIFI_MODE = 10,
    KISLAP_WIFI_BEGIN = 11,
    KISLAP_WIFI_STATUS = 12,
    KISLAP_WIFI_DISCONNECT = 13,
    KISLAP_WIFI_INFO = 14,
    KISLAP_WIFI_HOSTNAME = 15,
    KISLAP_WIFI_SCAN = 16,
    KISLAP_WIFI_AP_BEGIN = 17,
    KISLAP_WIFI_AP_END = 18,
    KISLAP_WIFI_AP_INFO = 19,
    KISLAP_WIFI_CONFIG = 20,
    KISLAP_NET_RESOLVE = 30,
    KISLAP_TCP_CONNECT = 31,
    KISLAP_TCP_WRITE = 32,
    KISLAP_TCP_AVAILABLE = 33,
    KISLAP_TCP_READ = 34,
    KISLAP_TCP_STATE = 35,
    KISLAP_TCP_CLOSE = 36,
    KISLAP_TCP_PEER = 37,
    KISLAP_TCP_LISTEN = 38,
    KISLAP_TCP_ACCEPT = 39,
    KISLAP_UDP_OPEN = 45,
    KISLAP_UDP_SEND = 46,
    KISLAP_UDP_NEXT = 47,
    KISLAP_UDP_READ = 48,
    KISLAP_UDP_CLOSE = 49,
    KISLAP_NOW_BEGIN = 60,
    KISLAP_NOW_END = 61,
    KISLAP_NOW_SEND = 62,
};

// The kinds of news KISLAP_RADIO_NEWS answers with.
enum {
    KISLAP_NEWS_WIFI = 1,
    KISLAP_NEWS_NOW_RECEIVED = 2,
    KISLAP_NEWS_NOW_SENT = 3,
};

// What KISLAP_CHIP_INFO can be asked.
enum {
    KISLAP_INFO_MODEL = 0,
    KISLAP_INFO_CORES = 1,
    KISLAP_INFO_MEGAHERTZ = 2,
    KISLAP_INFO_FLASH = 3,
    KISLAP_INFO_MAC = 4,
    KISLAP_INFO_HEAP = 5,
    KISLAP_INFO_SKETCH = 6,
    KISLAP_INFO_CRASHES = 7,
    KISLAP_INFO_PIN = 10,
};

// The pins a chip uses when a sketch names none: what KISLAP_INFO_PIN is asked for.
enum {
    KISLAP_PIN_SDA = 0,
    KISLAP_PIN_SCL = 1,
    KISLAP_PIN_SCK = 2,
    KISLAP_PIN_MISO = 3,
    KISLAP_PIN_MOSI = 4,
    KISLAP_PIN_SS = 5,
    KISLAP_PIN_TX = 6,
    KISLAP_PIN_RX = 7,
    KISLAP_PIN_LED = 8,
};

static inline long kislap_call(long number, long a0, long a1, long a2, long a3, long a4, long a5) {
    register long r10 __asm__("a0") = a0;
    register long r11 __asm__("a1") = a1;
    register long r12 __asm__("a2") = a2;
    register long r13 __asm__("a3") = a3;
    register long r14 __asm__("a4") = a4;
    register long r15 __asm__("a5") = a5;
    register long r17 __asm__("a7") = number;
    __asm__ volatile("ecall" : "+r"(r10), "+r"(r11) : "r"(r12), "r"(r13), "r"(r14), "r"(r15), "r"(r17) : "memory");
    return r10;
}

// The same, for a request that answers with two numbers: the second goes to *second.
static inline long kislap_call2(long number, long a0, long a1, long a2, long a3, long a4, long a5, long *second) {
    register long r10 __asm__("a0") = a0;
    register long r11 __asm__("a1") = a1;
    register long r12 __asm__("a2") = a2;
    register long r13 __asm__("a3") = a3;
    register long r14 __asm__("a4") = a4;
    register long r15 __asm__("a5") = a5;
    register long r17 __asm__("a7") = number;
    __asm__ volatile("ecall" : "+r"(r10), "+r"(r11) : "r"(r12), "r"(r13), "r"(r14), "r"(r15), "r"(r17) : "memory");
    *second = r11;
    return r10;
}

// Asks the radio of the chip for something: `a` and `b` are two numbers, `data` is what is
// given, `out` where the answer goes and `room` how much of it fits. Returns the number the
// request answers with; how many bytes of answer were written goes to *got.
static inline long kislap_radio(long request, long a, long b, const void *data, size_t length, void *out, size_t room, long *got) {
    register long r10 __asm__("a0") = request;
    register long r11 __asm__("a1") = a;
    register long r12 __asm__("a2") = b;
    register long r13 __asm__("a3") = (long)data;
    register long r14 __asm__("a4") = (long)length;
    register long r15 __asm__("a5") = (long)out;
    register long r16 __asm__("a6") = (long)room;
    register long r17 __asm__("a7") = KISLAP_RADIO;
    __asm__ volatile("ecall" : "+r"(r10), "+r"(r11) : "r"(r12), "r"(r13), "r"(r14), "r"(r15), "r"(r16), "r"(r17) : "memory");
    if (got) {
        *got = r11;
    }
    return r10;
}

// The radio's own beginning: names the routine that is run when there is news. Safe to
// call again. It is in WiFi.cpp.
void kislap_radio_start(void);

static inline uint64_t kislap_micros(void) {
    long high = 0;
    unsigned long low = (unsigned long)kislap_call2(KISLAP_MICROS, 0, 0, 0, 0, 0, 0, &high);
    return ((uint64_t)(unsigned long)high << 32) | low;
}

// Waits until the chip's clock shows so many microseconds since it started. Interrupts are
// served meanwhile.
static inline void kislap_sleep_until(uint64_t micros) {
    kislap_call(KISLAP_SLEEP_UNTIL, (long)(uint32_t)micros, (long)(uint32_t)(micros >> 32), 0, 0, 0, 0);
}

#ifdef __cplusplus
}
#endif

#endif
