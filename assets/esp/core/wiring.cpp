// The pins, the clock, the measuring and the pulsing: each is a request to the chip.
#include "Arduino.h"
#include "esp_timer.h"

extern "C" {

void kislap_interrupts(int on) {
    if (on) {
        __asm__ volatile("csrsi mstatus, 8");
    } else {
        __asm__ volatile("csrci mstatus, 8");
    }
}

static unsigned critical_depth = 0;

void kislap_critical(int enter) {
    if (enter) {
        __asm__ volatile("csrci mstatus, 8");
        ++critical_depth;
    } else if (critical_depth && --critical_depth == 0) {
        __asm__ volatile("csrsi mstatus, 8");
    }
}

// The registers of the pins. Kislap's chip is asked for its pins one at a time, and has no
// words of memory that are the pins: a library that writes to such a word to be fast (the
// software SPI of Adafruit BusIO, FastLED) moves no pin here, and is told so, once.
volatile uint32_t *kislap_pin_register(int port, int which) {
    static volatile uint32_t words[2][3];
    static bool said = false;
    if (!said) {
        said = true;
        Serial.println("Kislap: its ESP32 has no pin registers to write to directly yet. A library that does so to be fast moves no pin: use the hardware SPI or the I2C of that library.");
    }
    return &words[port ? 1 : 0][which % 3];
}

// A register of the chip, read by its address. Kislap's chip has none of them in its
// memory. The one a sketch reads so is the generator of random numbers in its hardware
// (at 0x3FF75144 on the first ESP32, 0x6003507C on the S2 and the S3, 0x600260B0 on the
// C3): that one answers with a random number. Any other reads as nothing.
uint32_t kislap_peri_read(uint32_t address) {
    if (address == 0x3FF75144u || address == 0x6003507Cu || address == 0x60035110u || address == 0x600260B0u || address == 0x600B2808u) {
        return esp_random();
    }
    return 0;
}

void yield(void) {
    kislap_call(KISLAP_YIELD, 0, 0, 0, 0, 0, 0);
}

unsigned long micros(void) {
    return (unsigned long)kislap_micros();
}

unsigned long millis(void) {
    return (unsigned long)(kislap_micros() / 1000);
}

void delay(uint32_t ms) {
    kislap_sleep_until(kislap_micros() + (uint64_t)ms * 1000);
}

void delayMicroseconds(uint32_t us) {
    kislap_sleep_until(kislap_micros() + us);
}

// A pin number beyond the chip's last pin is its light that takes a colour, as the boards
// of the Arduino core name it (LED_BUILTIN on an ESP32-S3). The chip knows which that is:
// nothing here depends on which chip of the family the sketch is built for.
void pinMode(uint8_t pin, uint8_t mode) {
    kislap_call(KISLAP_PIN_MODE, pin, mode, 0, 0, 0, 0);
}

void rgbLedWrite(uint8_t pin, uint8_t red, uint8_t green, uint8_t blue) {
    kislap_call(KISLAP_RGB_WRITE, pin, red, green, blue, 0, 0);
}

void digitalWrite(uint8_t pin, uint8_t value) {
    kislap_call(KISLAP_PIN_WRITE, pin, value, 0, 0, 0, 0);
}

int digitalRead(uint8_t pin) {
    return (int)kislap_call(KISLAP_PIN_READ, pin, 0, 0, 0, 0, 0);
}

uint16_t analogRead(uint8_t pin) {
    return (uint16_t)kislap_call(KISLAP_ADC_READ, pin, 0, 0, 0, 0, 0);
}

uint32_t analogReadMilliVolts(uint8_t pin) {
    return (uint32_t)kislap_call(KISLAP_ADC_READ, pin, 1, 0, 0, 0, 0);
}

void analogReadResolution(uint8_t bits) {
    kislap_call(KISLAP_ADC_SET, 0, bits, 0, 0, 0, 0);
}

void analogSetWidth(uint8_t bits) {
    analogReadResolution(bits);
}

void analogSetAttenuation(adc_attenuation_t attenuation) {
    kislap_call(KISLAP_ADC_SET, 1, attenuation, 0, 0, 0, 0);
}

void analogSetPinAttenuation(uint8_t pin, adc_attenuation_t attenuation) {
    kislap_call(KISLAP_ADC_SET, 2, attenuation, pin, 0, 0, 0);
}

// What analogWrite pulses at, for each pin that has been given another than the usual.
static uint32_t analog_hertz = 1000;
static uint8_t analog_bits = 8;

void analogWrite(uint8_t pin, int value) {
    if (kislap_call(KISLAP_PWM_READ, pin, 1, 0, 0, 0, 0) == 0) {
        if (!ledcAttach(pin, analog_hertz, analog_bits)) {
            return;
        }
    }
    ledcWrite(pin, (uint32_t)value);
}

void analogWriteFrequency(uint8_t pin, uint32_t freq) {
    analog_hertz = freq;
    if (kislap_call(KISLAP_PWM_READ, pin, 1, 0, 0, 0, 0) != 0) {
        ledcChangeFrequency(pin, freq, analog_bits);
    }
}

void analogWriteResolution(uint8_t pin, uint8_t bits) {
    analog_bits = bits;
    if (kislap_call(KISLAP_PWM_READ, pin, 1, 0, 0, 0, 0) != 0) {
        ledcChangeFrequency(pin, analog_hertz, bits);
    }
}

void dacWrite(uint8_t pin, uint8_t value) {
    kislap_call(KISLAP_DAC_WRITE, pin, value, 0, 0, 0, 0);
}

void dacDisable(uint8_t pin) {
    kislap_call(KISLAP_PIN_MODE, pin, INPUT, 0, 0, 0, 0);
}

int touchRead(uint8_t pin) {
    (void)pin;
    return 60;
}

bool ledcAttach(uint8_t pin, uint32_t freq, uint8_t resolution) {
    return kislap_call(KISLAP_PWM_ATTACH, pin, (long)freq, resolution, 0, 0, 0) != 0;
}

bool ledcAttachChannel(uint8_t pin, uint32_t freq, uint8_t resolution, int8_t channel) {
    (void)channel;
    return ledcAttach(pin, freq, resolution);
}

bool ledcWrite(uint8_t pin, uint32_t duty) {
    return kislap_call(KISLAP_PWM_WRITE, pin, (long)duty, 0, 0, 0, 0) != 0;
}

bool ledcWriteChannel(uint8_t channel, uint32_t duty) {
    (void)channel;
    (void)duty;
    return false;
}

uint32_t ledcWriteTone(uint8_t pin, uint32_t freq) {
    if (freq == 0) {
        ledcWrite(pin, 0);
        return 0;
    }
    // A tone is a square wave: on for half of each cycle.
    if (!kislap_call(KISLAP_PWM_ATTACH, pin, (long)freq, 10, 0, 0, 0)) {
        return 0;
    }
    ledcWrite(pin, 512);
    return freq;
}

uint32_t ledcWriteNote(uint8_t pin, note_t note, uint8_t octave) {
    static const uint16_t frequencies[12] = {4186, 4435, 4699, 4978, 5274, 5588, 5920, 6272, 6645, 7040, 7459, 7902};
    if (octave > 8 || note >= NOTE_MAX) {
        return 0;
    }
    return ledcWriteTone(pin, frequencies[note] / (uint32_t)(1 << (8 - octave)));
}

uint32_t ledcRead(uint8_t pin) {
    return (uint32_t)kislap_call(KISLAP_PWM_READ, pin, 0, 0, 0, 0, 0);
}

uint32_t ledcReadFreq(uint8_t pin) {
    return (uint32_t)kislap_call(KISLAP_PWM_READ, pin, 1, 0, 0, 0, 0);
}

bool ledcDetach(uint8_t pin) {
    kislap_call(KISLAP_PWM_DETACH, pin, 0, 0, 0, 0, 0);
    return true;
}

uint32_t ledcChangeFrequency(uint8_t pin, uint32_t freq, uint8_t resolution) {
    return kislap_call(KISLAP_PWM_ATTACH, pin, (long)freq, resolution, 0, 0, 0) ? freq : 0;
}

void attachInterruptArg(uint8_t pin, void (*routine)(void *), void *argument, int mode) {
    kislap_call(KISLAP_IRQ_ATTACH, pin, (long)routine, (long)argument, mode, 0, 0);
}

void attachInterrupt(uint8_t pin, void (*routine)(void), int mode) {
    // A routine that takes nothing is called with something it does not look at.
    kislap_call(KISLAP_IRQ_ATTACH, pin, (long)routine, 0, mode, 0, 0);
}

void detachInterrupt(uint8_t pin) {
    kislap_call(KISLAP_IRQ_DETACH, pin, 0, 0, 0, 0, 0);
}

unsigned long pulseIn(uint8_t pin, uint8_t state, unsigned long timeout) {
    return (unsigned long)kislap_call(KISLAP_PULSE_IN, pin, state, (long)timeout, 0, 0, 0);
}

unsigned long pulseInLong(uint8_t pin, uint8_t state, unsigned long timeout) {
    return pulseIn(pin, state, timeout);
}

void shiftOut(uint8_t dataPin, uint8_t clockPin, uint8_t bitOrder, uint8_t value) {
    for (uint8_t i = 0; i < 8; ++i) {
        uint8_t bit = bitOrder == LSBFIRST ? i : 7 - i;
        digitalWrite(dataPin, (value >> bit) & 1);
        digitalWrite(clockPin, HIGH);
        digitalWrite(clockPin, LOW);
    }
}

uint8_t shiftIn(uint8_t dataPin, uint8_t clockPin, uint8_t bitOrder) {
    uint8_t value = 0;
    for (uint8_t i = 0; i < 8; ++i) {
        digitalWrite(clockPin, HIGH);
        uint8_t bit = bitOrder == LSBFIRST ? i : 7 - i;
        value |= (uint8_t)(digitalRead(dataPin) << bit);
        digitalWrite(clockPin, LOW);
    }
    return value;
}

void initArduino(void) {}

bool btStarted(void) {
    return false;
}

bool psramFound(void) {
    return false;
}

void *ps_malloc(size_t size) {
    return malloc(size);
}

void *ps_calloc(size_t count, size_t size) {
    return calloc(count, size);
}

void *ps_realloc(void *block, size_t size) {
    return realloc(block, size);
}

float temperatureRead(void) {
    return 38.5f;
}

uint32_t getCpuFrequencyMhz(void) {
    return (uint32_t)kislap_call(KISLAP_CHIP_INFO, KISLAP_INFO_MEGAHERTZ, 0, 0, 0, 0, 0);
}

bool setCpuFrequencyMhz(uint32_t megahertz) {
    (void)megahertz;
    return true;
}

uint32_t getXtalFrequencyMhz(void) {
    return 40;
}

uint32_t getApbFrequency(void) {
    return 80000000;
}

int log_printf(const char *format, ...) {
    char text[256];
    va_list arguments;
    va_start(arguments, format);
    int length = vsnprintf(text, sizeof text, format, arguments);
    va_end(arguments);
    if (length > (int)sizeof text - 1) {
        length = (int)sizeof text - 1;
    }
    if (length > 0) {
        kislap_call(KISLAP_WRITE, 0, (long)text, length, 0, 0, 0);
    }
    return length;
}

}  // extern "C"

unsigned long pulseIn(uint8_t pin, uint8_t state) {
    return pulseIn(pin, state, 1000000UL);
}

unsigned long pulseInLong(uint8_t pin, uint8_t state) {
    return pulseIn(pin, state, 1000000UL);
}

uint16_t makeWord(uint16_t w) {
    return w;
}

uint16_t makeWord(uint8_t h, uint8_t l) {
    return (uint16_t)((h << 8) | l);
}

// A tone: the pin is pulsed half on, and a timer ends it when it was given a length.
static esp_timer_handle_t tone_timer = nullptr;
static uint8_t tone_pin = 255;

static void tone_over(void *) {
    if (tone_pin != 255) {
        ledcDetach(tone_pin);
        tone_pin = 255;
    }
}

void tone(uint8_t pin, unsigned int frequency, unsigned long duration) {
    if (tone_pin != 255 && tone_pin != pin) {
        ledcDetach(tone_pin);
    }
    if (tone_timer) {
        esp_timer_stop(tone_timer);
    }
    tone_pin = pin;
    ledcWriteTone(pin, frequency);
    if (duration) {
        if (!tone_timer) {
            esp_timer_create_args_t made = {tone_over, nullptr, ESP_TIMER_TASK, "tone", false};
            esp_timer_create(&made, &tone_timer);
        }
        esp_timer_start_once(tone_timer, (uint64_t)duration * 1000);
    }
}

void noTone(uint8_t pin) {
    if (tone_timer) {
        esp_timer_stop(tone_timer);
    }
    ledcDetach(pin);
    if (tone_pin == pin) {
        tone_pin = 255;
    }
}

static bool seeded = false;

void randomSeed(unsigned long seed) {
    if (seed != 0) {
        srand((unsigned)seed);
        seeded = true;
    }
}

long random(long most) {
    if (most <= 0) {
        return 0;
    }
    // A sketch that never gave a seed gets what the chip's own noise gives, as on a board.
    uint32_t value = seeded ? (uint32_t)rand() : esp_random();
    return (long)(value % (uint32_t)most);
}

long random(long least, long most) {
    if (least >= most) {
        return least;
    }
    return random(most - least) + least;
}

long map(long x, long in_min, long in_max, long out_min, long out_max) {
    const long run = in_max - in_min;
    if (run == 0) {
        return -1;
    }
    const long rise = out_max - out_min;
    const long delta = x - in_min;
    return (long)((long long)delta * rise / run) + out_min;
}
