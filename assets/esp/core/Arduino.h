// Kislap's Arduino core for the ESP32 family: what a sketch for the Arduino core of
// Espressif expects to find, written anew for the chip that Kislap runs.
#ifndef Arduino_h
#define Arduino_h

#include <ctype.h>
#include <inttypes.h>
#include <math.h>
#include <stdarg.h>
#include <stdbool.h>
#include <stddef.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

#include "esp_arduino_version.h"
#include "kislap_host.h"
#include "sdkconfig.h"

#ifndef ESP32
#define ESP32 1
#endif
#ifndef ARDUINO
#define ARDUINO 10812
#endif
#ifndef ARDUINO_ARCH_ESP32
#define ARDUINO_ARCH_ESP32 1
#endif
#ifndef F_CPU
#define F_CPU (CONFIG_ESP_DEFAULT_CPU_FREQ_MHZ * 1000000U)
#endif

#define LOW 0x0
#define HIGH 0x1

// How a pin is set, with the numbers the ESP32 core gives them.
#define INPUT 0x01
#define OUTPUT 0x03
#define PULLUP 0x04
#define INPUT_PULLUP 0x05
#define PULLDOWN 0x08
#define INPUT_PULLDOWN 0x09
#define OPEN_DRAIN 0x10
#define OUTPUT_OPEN_DRAIN 0x13
#define ANALOG 0xC0

// On which change of a pin a routine is run.
#define DISABLED 0x00
#define RISING 0x01
#define FALLING 0x02
#define CHANGE 0x03
#define ONLOW 0x04
#define ONHIGH 0x05
#define ONLOW_WE 0x0C
#define ONHIGH_WE 0x0D

// The pin of the BOOT button of a board, as the core of Espressif names it: GPIO 9 on the
// chips with a RISC-V processor, GPIO 0 on the others.
#if defined(CONFIG_IDF_TARGET_ESP32C3) || defined(CONFIG_IDF_TARGET_ESP32C6) || defined(CONFIG_IDF_TARGET_ESP32H2)
#define BOOT_PIN 9
#else
#define BOOT_PIN 0
#endif

#define PI 3.1415926535897932384626433832795
#define HALF_PI 1.5707963267948966192313216916398
#define TWO_PI 6.283185307179586476925286766559
#define DEG_TO_RAD 0.017453292519943295769236907684886
#define RAD_TO_DEG 57.295779513082320876798154814105
#define EULER 2.718281828459045235360287471352

#define SERIAL 0x0
#define DISPLAY 0x1

#define LSBFIRST 0
#define MSBFIRST 1

#define DEFAULT 1
#define EXTERNAL 0

#define NOT_A_PIN -1
#define NOT_A_PORT -1
#define NOT_AN_INTERRUPT -1
#define NOT_ON_TIMER 0

// Where things are put on a real chip. Here all of it is in the one flash and the one memory.
#define IRAM_ATTR
#define DRAM_ATTR
#define RTC_DATA_ATTR
#define RTC_NOINIT_ATTR
#define RTC_IRAM_ATTR
#define ICACHE_RAM_ATTR
#define ICACHE_FLASH_ATTR
#define FORCE_INLINE_ATTR static inline __attribute__((always_inline))
#define WORD_ALIGNED_ATTR __attribute__((aligned(4)))

#define radians(deg) ((deg) * DEG_TO_RAD)
#define degrees(rad) ((rad) * RAD_TO_DEG)
#define sq(x) ((x) * (x))
#define constrain(amt, low, high) ((amt) < (low) ? (low) : ((amt) > (high) ? (high) : (amt)))

#define sei() kislap_interrupts(1)
#define cli() kislap_interrupts(0)
#define interrupts() sei()
#define noInterrupts() cli()

#define clockCyclesPerMicrosecond() ((long int)CONFIG_ESP_DEFAULT_CPU_FREQ_MHZ)
#define clockCyclesToMicroseconds(a) ((a) / clockCyclesPerMicrosecond())
#define microsecondsToClockCycles(a) ((a) * clockCyclesPerMicrosecond())

#define lowByte(w) ((uint8_t)((w) & 0xff))
#define highByte(w) ((uint8_t)((w) >> 8))

#define bitRead(value, bit) (((value) >> (bit)) & 0x01)
#define bitSet(value, bit) ((value) |= (1UL << (bit)))
#define bitClear(value, bit) ((value) &= ~(1UL << (bit)))
#define bitToggle(value, bit) ((value) ^= (1UL << (bit)))
#define bitWrite(value, bit, bitvalue) ((bitvalue) ? bitSet(value, bit) : bitClear(value, bit))
#define bit(b) (1UL << (b))
#define _BV(b) (1UL << (b))

#define digitalPinToPort(pin) (((pin) > 31) ? 1 : 0)
#define digitalPinToBitMask(pin) (1UL << (((pin) > 31) ? ((pin) - 32) : (pin)))
// The registers of the pins, which some libraries write to directly to be fast. Kislap's
// chip does not have them yet: see kislap_pin_register in wiring.cpp.
#define portOutputRegister(port) kislap_pin_register((port), 0)
#define portInputRegister(port) kislap_pin_register((port), 1)
#define portModeRegister(port) kislap_pin_register((port), 2)
// A register of the chip read by its address, as a few libraries do for one thing: a
// random number from the generator in its hardware. See kislap_peri_read in wiring.cpp.
#define READ_PERI_REG(address) kislap_peri_read((uint32_t)(address))
#define WRITE_PERI_REG(address, value) ((void)(address), (void)(value))
#define digitalPinToTimer(pin) (0)
#define digitalPinToInterrupt(pin) (((pin) < SOC_GPIO_PIN_COUNT) ? (pin) : NOT_AN_INTERRUPT)
#define digitalPinHasPWM(pin) ((pin) < SOC_GPIO_PIN_COUNT)
#define analogInputToDigitalPin(p) (p)

#define NUM_DIGITAL_PINS SOC_GPIO_PIN_COUNT
#define EXTERNAL_NUM_INTERRUPTS NUM_DIGITAL_PINS

typedef bool boolean;
typedef uint8_t byte;
typedef unsigned int word;

#include "pins_arduino.h"

#ifdef __cplusplus
extern "C" {
#endif

volatile uint32_t *kislap_pin_register(int port, int which);
uint32_t kislap_peri_read(uint32_t address);
void kislap_interrupts(int on);

void yield(void);
unsigned long millis(void);
unsigned long micros(void);
void delay(uint32_t ms);
void delayMicroseconds(uint32_t us);

void pinMode(uint8_t pin, uint8_t mode);
void digitalWrite(uint8_t pin, uint8_t value);
int digitalRead(uint8_t pin);

uint16_t analogRead(uint8_t pin);
uint32_t analogReadMilliVolts(uint8_t pin);
void analogReadResolution(uint8_t bits);
void analogSetWidth(uint8_t bits);
typedef enum {
    ADC_0db = 0,
    ADC_2_5db = 1,
    ADC_6db = 2,
    ADC_11db = 3,
    ADC_12db = 3,
    ADC_ATTENDB_MAX
} adc_attenuation_t;
void analogSetAttenuation(adc_attenuation_t attenuation);
void analogSetPinAttenuation(uint8_t pin, adc_attenuation_t attenuation);
void analogWrite(uint8_t pin, int value);
void analogWriteFrequency(uint8_t pin, uint32_t freq);
void analogWriteResolution(uint8_t pin, uint8_t bits);
void dacWrite(uint8_t pin, uint8_t value);
void dacDisable(uint8_t pin);
int touchRead(uint8_t pin);

bool ledcAttach(uint8_t pin, uint32_t freq, uint8_t resolution);
bool ledcAttachChannel(uint8_t pin, uint32_t freq, uint8_t resolution, int8_t channel);
bool ledcWrite(uint8_t pin, uint32_t duty);
bool ledcWriteChannel(uint8_t channel, uint32_t duty);
uint32_t ledcWriteTone(uint8_t pin, uint32_t freq);
uint32_t ledcRead(uint8_t pin);
uint32_t ledcReadFreq(uint8_t pin);
bool ledcDetach(uint8_t pin);
uint32_t ledcChangeFrequency(uint8_t pin, uint32_t freq, uint8_t resolution);
typedef enum { NOTE_C, NOTE_Cs, NOTE_D, NOTE_Eb, NOTE_E, NOTE_F, NOTE_Fs, NOTE_G, NOTE_Gs, NOTE_A, NOTE_Bb, NOTE_B, NOTE_MAX } note_t;
uint32_t ledcWriteNote(uint8_t pin, note_t note, uint8_t octave);

void attachInterrupt(uint8_t pin, void (*routine)(void), int mode);
void attachInterruptArg(uint8_t pin, void (*routine)(void *), void *argument, int mode);
void detachInterrupt(uint8_t pin);

unsigned long pulseIn(uint8_t pin, uint8_t state, unsigned long timeout);
unsigned long pulseInLong(uint8_t pin, uint8_t state, unsigned long timeout);
void shiftOut(uint8_t dataPin, uint8_t clockPin, uint8_t bitOrder, uint8_t value);
uint8_t shiftIn(uint8_t dataPin, uint8_t clockPin, uint8_t bitOrder);

void rgbLedWrite(uint8_t pin, uint8_t red, uint8_t green, uint8_t blue);
#define neopixelWrite rgbLedWrite

void initArduino(void);
void setup(void);
void loop(void);

bool btStarted(void);
bool psramFound(void);
void *ps_malloc(size_t size);
void *ps_calloc(size_t count, size_t size);
void *ps_realloc(void *block, size_t size);
float temperatureRead(void);
uint32_t getCpuFrequencyMhz(void);
bool setCpuFrequencyMhz(uint32_t megahertz);
uint32_t getXtalFrequencyMhz(void);
uint32_t getApbFrequency(void);
uint32_t esp_random(void);
void esp_fill_random(void *buffer, size_t length);
void esp_restart(void) __attribute__((noreturn));
uint32_t esp_get_free_heap_size(void);
uint32_t esp_get_minimum_free_heap_size(void);

#ifdef __cplusplus
}

#include <algorithm>
#include <cmath>

#include "Esp.h"
#include "HardwareSerial.h"
#include "IPAddress.h"
#include "Stream.h"
#include "WCharacter.h"
#include "WString.h"
#include "binary.h"
#include "esp32-hal-log.h"
#include "freertos/FreeRTOS.h"
#include "pgmspace.h"

using std::abs;
using std::isinf;
using std::isnan;
using std::max;
using std::min;
using std::round;

uint16_t makeWord(uint16_t w);
uint16_t makeWord(uint8_t h, uint8_t l);
#define word(...) makeWord(__VA_ARGS__)

void tone(uint8_t pin, unsigned int frequency, unsigned long duration = 0);
void noTone(uint8_t pin);

long random(long);
long random(long, long);
void randomSeed(unsigned long);
long map(long, long, long, long, long);

unsigned long pulseIn(uint8_t pin, uint8_t state);
unsigned long pulseInLong(uint8_t pin, uint8_t state);

// The hour of the world, from a time server once the board is on a network.
extern "C" void configTime(long gmtOffset_sec, int daylightOffset_sec, const char *server1, const char *server2 = nullptr, const char *server3 = nullptr);
extern "C" void configTzTime(const char *tz, const char *server1, const char *server2 = nullptr, const char *server3 = nullptr);
extern "C" bool getLocalTime(struct tm *info, uint32_t ms = 5000);

#else

#include "pgmspace.h"

#define abs(x) ((x) > 0 ? (x) : -(x))
#define max(a, b) ((a) > (b) ? (a) : (b))
#define min(a, b) ((a) < (b) ? (a) : (b))
#define round(x) ((x) >= 0 ? (long)((x) + 0.5) : (long)((x) - 0.5))

#endif

#endif
