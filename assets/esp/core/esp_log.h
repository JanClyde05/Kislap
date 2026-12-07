// The messages of Espressif's own framework, which libraries written for it print.
#ifndef KISLAP_ESP_LOG_H
#define KISLAP_ESP_LOG_H

#include "esp32-hal-log.h"

typedef enum { ESP_LOG_NONE, ESP_LOG_ERROR, ESP_LOG_WARN, ESP_LOG_INFO, ESP_LOG_DEBUG, ESP_LOG_VERBOSE } esp_log_level_t;

#define KISLAP_ESP_LOG(level, letter, tag, format, ...)                                  \
    do {                                                                                 \
        if (ARDUHAL_LOG_LEVEL >= (level)) {                                              \
            log_printf(letter " (%lu) %s: " format "\r\n", millis(), tag, ##__VA_ARGS__); \
        }                                                                                \
    } while (0)

#define ESP_LOGE(tag, format, ...) KISLAP_ESP_LOG(ARDUHAL_LOG_LEVEL_ERROR, "E", tag, format, ##__VA_ARGS__)
#define ESP_LOGW(tag, format, ...) KISLAP_ESP_LOG(ARDUHAL_LOG_LEVEL_WARN, "W", tag, format, ##__VA_ARGS__)
#define ESP_LOGI(tag, format, ...) KISLAP_ESP_LOG(ARDUHAL_LOG_LEVEL_INFO, "I", tag, format, ##__VA_ARGS__)
#define ESP_LOGD(tag, format, ...) KISLAP_ESP_LOG(ARDUHAL_LOG_LEVEL_DEBUG, "D", tag, format, ##__VA_ARGS__)
#define ESP_LOGV(tag, format, ...) KISLAP_ESP_LOG(ARDUHAL_LOG_LEVEL_VERBOSE, "V", tag, format, ##__VA_ARGS__)
#define ESP_EARLY_LOGE ESP_LOGE
#define ESP_EARLY_LOGW ESP_LOGW
#define ESP_EARLY_LOGI ESP_LOGI
#define ESP_EARLY_LOGD ESP_LOGD
#define ESP_EARLY_LOGV ESP_LOGV

static inline void esp_log_level_set(const char *tag, esp_log_level_t level) {
    (void)tag;
    (void)level;
}

#endif
