// The messages of the core and of libraries. On a board they are printed only when the
// "Core Debug Level" of the Arduino IDE is raised; it is "None" unless a sketch is built
// with CORE_DEBUG_LEVEL set.
#ifndef ESP32_HAL_LOG_H
#define ESP32_HAL_LOG_H

#include <stdio.h>

#define ARDUHAL_LOG_LEVEL_NONE 0
#define ARDUHAL_LOG_LEVEL_ERROR 1
#define ARDUHAL_LOG_LEVEL_WARN 2
#define ARDUHAL_LOG_LEVEL_INFO 3
#define ARDUHAL_LOG_LEVEL_DEBUG 4
#define ARDUHAL_LOG_LEVEL_VERBOSE 5

#ifndef CORE_DEBUG_LEVEL
#define CORE_DEBUG_LEVEL 0
#endif
#define ARDUHAL_LOG_LEVEL CORE_DEBUG_LEVEL

#ifdef __cplusplus
extern "C" {
#endif
unsigned long millis(void);
int log_printf(const char *format, ...) __attribute__((format(printf, 1, 2)));
#ifdef __cplusplus
}
#endif

#define KISLAP_LOG(level, letter, format, ...)                                                      \
    do {                                                                                            \
        if (ARDUHAL_LOG_LEVEL >= (level)) {                                                         \
            log_printf("[%6lu][" letter "][%s:%u] %s(): " format "\r\n", millis(), __FILE_NAME__, __LINE__, __FUNCTION__, ##__VA_ARGS__); \
        }                                                                                           \
    } while (0)

#define log_v(format, ...) KISLAP_LOG(ARDUHAL_LOG_LEVEL_VERBOSE, "V", format, ##__VA_ARGS__)
#define log_d(format, ...) KISLAP_LOG(ARDUHAL_LOG_LEVEL_DEBUG, "D", format, ##__VA_ARGS__)
#define log_i(format, ...) KISLAP_LOG(ARDUHAL_LOG_LEVEL_INFO, "I", format, ##__VA_ARGS__)
#define log_w(format, ...) KISLAP_LOG(ARDUHAL_LOG_LEVEL_WARN, "W", format, ##__VA_ARGS__)
#define log_e(format, ...) KISLAP_LOG(ARDUHAL_LOG_LEVEL_ERROR, "E", format, ##__VA_ARGS__)
#define log_n(format, ...) log_printf(format "\r\n", ##__VA_ARGS__)
#define isr_log_v log_v
#define isr_log_d log_d
#define isr_log_i log_i
#define isr_log_w log_w
#define isr_log_e log_e
#define isr_log_n log_n

#endif
