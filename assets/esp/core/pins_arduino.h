// The pins a sketch can name without their number, for each chip of the family: the same
// names and numbers as the boards of the Arduino core for the ESP32 have.
#ifndef Pins_Arduino_h
#define Pins_Arduino_h

#include <stdint.h>

#include "sdkconfig.h"

#if KISLAP_CHIP == 0
// ESP32 Dev Module.
static const uint8_t LED_BUILTIN = 2;
#define BUILTIN_LED LED_BUILTIN
#define LED_BUILTIN LED_BUILTIN
static const uint8_t TX = 1, RX = 3;
static const uint8_t SDA = 21, SCL = 22;
static const uint8_t SS = 5, MOSI = 23, MISO = 19, SCK = 18;
static const uint8_t A0 = 36, A3 = 39, A4 = 32, A5 = 33, A6 = 34, A7 = 35;
static const uint8_t A10 = 4, A11 = 0, A12 = 2, A13 = 15, A14 = 13, A15 = 12, A16 = 14, A17 = 27, A18 = 25, A19 = 26;
static const uint8_t T0 = 4, T1 = 0, T2 = 2, T3 = 15, T4 = 13, T5 = 12, T6 = 14, T7 = 27, T8 = 33, T9 = 32;
static const uint8_t DAC1 = 25, DAC2 = 26;
#elif KISLAP_CHIP == 1
// ESP32-S2 Dev Module.
static const uint8_t LED_BUILTIN = 15;
#define BUILTIN_LED LED_BUILTIN
#define LED_BUILTIN LED_BUILTIN
static const uint8_t TX = 43, RX = 44;
static const uint8_t SDA = 8, SCL = 9;
static const uint8_t SS = 34, MOSI = 35, MISO = 37, SCK = 36;
static const uint8_t A0 = 1, A1 = 2, A2 = 3, A3 = 4, A4 = 5, A5 = 6, A6 = 7, A7 = 8, A8 = 9, A9 = 10;
static const uint8_t A10 = 11, A11 = 12, A12 = 13, A13 = 14, A14 = 15, A15 = 16, A16 = 17, A17 = 18, A18 = 19, A19 = 20;
static const uint8_t T1 = 1, T2 = 2, T3 = 3, T4 = 4, T5 = 5, T6 = 6, T7 = 7, T8 = 8, T9 = 9, T10 = 10, T11 = 11, T12 = 12, T13 = 13, T14 = 14;
static const uint8_t DAC1 = 17, DAC2 = 18;
#elif KISLAP_CHIP == 2
// ESP32-S3 Dev Module. Its light is one that takes a colour, on GPIO 48: writing to
// LED_BUILTIN lights it white, as on the board.
#define RGB_BUILTIN (SOC_GPIO_PIN_COUNT + 48)
#define RGB_BRIGHTNESS 64
static const uint8_t LED_BUILTIN = SOC_GPIO_PIN_COUNT + 48;
#define BUILTIN_LED LED_BUILTIN
#define LED_BUILTIN LED_BUILTIN
static const uint8_t TX = 43, RX = 44;
static const uint8_t SDA = 8, SCL = 9;
static const uint8_t SS = 10, MOSI = 11, MISO = 13, SCK = 12;
static const uint8_t A0 = 1, A1 = 2, A2 = 3, A3 = 4, A4 = 5, A5 = 6, A6 = 7, A7 = 8, A8 = 9, A9 = 10;
static const uint8_t A10 = 11, A11 = 12, A12 = 13, A13 = 14, A14 = 15, A15 = 16, A16 = 17, A17 = 18, A18 = 19, A19 = 20;
static const uint8_t T1 = 1, T2 = 2, T3 = 3, T4 = 4, T5 = 5, T6 = 6, T7 = 7, T8 = 8, T9 = 9, T10 = 10, T11 = 11, T12 = 12, T13 = 13, T14 = 14;
#elif KISLAP_CHIP == 3
// ESP32-C3 Dev Module, with the light of the SuperMini on GPIO 8.
static const uint8_t LED_BUILTIN = 8;
#define BUILTIN_LED LED_BUILTIN
#define LED_BUILTIN LED_BUILTIN
static const uint8_t TX = 21, RX = 20;
static const uint8_t SDA = 8, SCL = 9;
static const uint8_t SS = 7, MOSI = 6, MISO = 5, SCK = 4;
static const uint8_t A0 = 0, A1 = 1, A2 = 2, A3 = 3, A4 = 4, A5 = 5;
#elif KISLAP_CHIP == 4
// ESP32-C6 Dev Module.
#define RGB_BUILTIN (SOC_GPIO_PIN_COUNT + 8)
#define RGB_BRIGHTNESS 64
static const uint8_t LED_BUILTIN = SOC_GPIO_PIN_COUNT + 8;
#define BUILTIN_LED LED_BUILTIN
#define LED_BUILTIN LED_BUILTIN
static const uint8_t TX = 16, RX = 17;
static const uint8_t SDA = 23, SCL = 22;
static const uint8_t SS = 18, MOSI = 19, MISO = 20, SCK = 21;
static const uint8_t A0 = 0, A1 = 1, A2 = 2, A3 = 3, A4 = 4, A5 = 5, A6 = 6;
#else
// ESP32-H2 Dev Module.
#define RGB_BUILTIN (SOC_GPIO_PIN_COUNT + 8)
#define RGB_BRIGHTNESS 64
static const uint8_t LED_BUILTIN = SOC_GPIO_PIN_COUNT + 8;
#define BUILTIN_LED LED_BUILTIN
#define LED_BUILTIN LED_BUILTIN
static const uint8_t TX = 24, RX = 23;
static const uint8_t SDA = 12, SCL = 22;
static const uint8_t SS = 0, MOSI = 25, MISO = 11, SCK = 10;
static const uint8_t A0 = 1, A1 = 2, A2 = 3, A3 = 4, A4 = 5;
#endif

#endif
