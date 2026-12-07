#include "Esp.h"

#include <malloc.h>

#include "Arduino.h"

EspClass ESP;

static uint32_t free_now() {
    struct mallinfo info = mallinfo();
    return (uint32_t)info.fordblks + (uint32_t)kislap_call(KISLAP_HEAP_LEFT, 0, 0, 0, 0, 0, 0);
}

void EspClass::restart() {
    esp_restart();
}

uint32_t EspClass::getHeapSize() {
    return (uint32_t)kislap_call(KISLAP_CHIP_INFO, KISLAP_INFO_HEAP, 0, 0, 0, 0, 0);
}

uint32_t EspClass::getFreeHeap() {
    return free_now();
}

uint32_t EspClass::getMinFreeHeap() {
    return free_now();
}

uint32_t EspClass::getMaxAllocHeap() {
    return (uint32_t)kislap_call(KISLAP_HEAP_LEFT, 0, 0, 0, 0, 0, 0);
}

uint32_t EspClass::getPsramSize() {
    return 0;
}

uint32_t EspClass::getFreePsram() {
    return 0;
}

uint16_t EspClass::getChipRevision() {
    return 2;
}

const char *EspClass::getChipModel() {
    static char model[24];
    kislap_call(KISLAP_CHIP_INFO, KISLAP_INFO_MODEL, (long)model, sizeof model, 0, 0, 0);
    return model;
}

uint8_t EspClass::getChipCores() {
    return (uint8_t)kislap_call(KISLAP_CHIP_INFO, KISLAP_INFO_CORES, 0, 0, 0, 0, 0);
}

uint32_t EspClass::getCpuFreqMHz() {
    return (uint32_t)kislap_call(KISLAP_CHIP_INFO, KISLAP_INFO_MEGAHERTZ, 0, 0, 0, 0, 0);
}

uint32_t EspClass::getCycleCount() {
    return (uint32_t)(kislap_micros() * getCpuFreqMHz());
}

const char *EspClass::getSdkVersion() {
    return "v5.5.1";
}

const char *EspClass::getCoreVersion() {
    return ESP_ARDUINO_VERSION_STR;
}

void EspClass::deepSleep(uint64_t microseconds) {
    // It sleeps, and wakes as from a reset.
    kislap_sleep_until(kislap_micros() + microseconds);
    esp_restart();
}

uint32_t EspClass::getFlashChipSize() {
    return (uint32_t)kislap_call(KISLAP_CHIP_INFO, KISLAP_INFO_FLASH, 0, 0, 0, 0, 0);
}

uint32_t EspClass::getSketchSize() {
    return (uint32_t)kislap_call(KISLAP_CHIP_INFO, KISLAP_INFO_SKETCH, 0, 0, 0, 0, 0);
}

uint32_t EspClass::getFreeSketchSpace() {
    return 0x140000 - getSketchSize();
}

uint64_t EspClass::getEfuseMac() {
    uint8_t mac[8] = {0, 0, 0, 0, 0, 0, 0, 0};
    kislap_call(KISLAP_CHIP_INFO, KISLAP_INFO_MAC, (long)mac, 6, 0, 0, 0);
    uint64_t value = 0;
    memcpy(&value, mac, 6);
    return value;
}
