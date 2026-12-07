// `ESP`: what a sketch can ask about the chip it runs on.
#ifndef ESP_H
#define ESP_H

#include <stdint.h>

#include "WString.h"

typedef enum { FM_QIO = 0x00, FM_QOUT = 0x01, FM_DIO = 0x02, FM_DOUT = 0x03, FM_FAST_READ = 0x04, FM_SLOW_READ = 0x05, FM_UNKNOWN = 0xff } FlashMode_t;

class EspClass {
  public:
    void restart();
    uint32_t getHeapSize();
    uint32_t getFreeHeap();
    uint32_t getMinFreeHeap();
    uint32_t getMaxAllocHeap();
    uint32_t getPsramSize();
    uint32_t getFreePsram();
    uint32_t getMinFreePsram() { return getFreePsram(); }
    uint32_t getMaxAllocPsram() { return getFreePsram(); }
    uint16_t getChipRevision();
    const char *getChipModel();
    uint8_t getChipCores();
    uint32_t getCpuFreqMHz();
    uint32_t getCycleCount();
    const char *getSdkVersion();
    const char *getCoreVersion();
    void deepSleep(uint64_t microseconds);
    uint32_t getFlashChipSize();
    uint32_t getFlashChipSpeed() { return 80000000; }
    FlashMode_t getFlashChipMode() { return FM_QIO; }
    uint32_t getSketchSize();
    String getSketchMD5() { return String("00000000000000000000000000000000"); }
    uint32_t getFreeSketchSpace();
    uint64_t getEfuseMac();
};

extern EspClass ESP;

#endif
