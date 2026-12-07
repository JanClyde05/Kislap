// How the calls of Espressif's framework say whether they went well.
#ifndef KISLAP_ESP_ERR_H
#define KISLAP_ESP_ERR_H

#include <stdint.h>

typedef int esp_err_t;

#define ESP_OK 0
#define ESP_FAIL -1
#define ESP_ERR_NO_MEM 0x101
#define ESP_ERR_INVALID_ARG 0x102
#define ESP_ERR_INVALID_STATE 0x103
#define ESP_ERR_INVALID_SIZE 0x104
#define ESP_ERR_NOT_FOUND 0x105
#define ESP_ERR_NOT_SUPPORTED 0x106
#define ESP_ERR_TIMEOUT 0x107
#define ESP_ERR_INVALID_RESPONSE 0x108
#define ESP_ERR_INVALID_CRC 0x109
#define ESP_ERR_INVALID_VERSION 0x10A
#define ESP_ERR_INVALID_MAC 0x10B
#define ESP_ERR_NOT_FINISHED 0x10C
#define ESP_ERR_WIFI_BASE 0x3000
#define ESP_ERR_ESPNOW_BASE (ESP_ERR_WIFI_BASE + 100)

#ifdef __cplusplus
extern "C" {
#endif
const char *esp_err_to_name(esp_err_t code);
void kislap_error_check(esp_err_t code, const char *file, int line);
#ifdef __cplusplus
}
#endif

#define ESP_ERROR_CHECK(x) kislap_error_check((x), __FILE__, __LINE__)
#define ESP_ERROR_CHECK_WITHOUT_ABORT(x) (x)

#endif
