// The hour of the world: a sketch names a time server and its distance from Greenwich, and
// asks for the time. On the chip the hour comes over the network a moment after it has
// joined one; here it comes from the air, which has the clock of the computer.
#include <sys/time.h>
#include <time.h>

#include "Arduino.h"
#include "WiFi.h"

extern "C" int64_t kislap_epoch_base;

static bool hour_wanted = false;

// Fetches the hour, when a sketch has asked for it at all. Run when a network is joined.
extern "C" void kislap_time_sync(void) {
    if (!hour_wanted) {
        return;
    }
    uint8_t bytes[8];
    long got = 0;
    kislap_radio(KISLAP_RADIO_CLOCK, 0, 0, nullptr, 0, bytes, sizeof bytes, &got);
    if (got == 8) {
        uint64_t now;
        memcpy(&now, bytes, sizeof now);
        kislap_epoch_base = static_cast<int64_t>(now) - static_cast<int64_t>(kislap_micros());
    }
}

// The zone as the C library wants it said: "UTC-8" is eight hours ahead of Greenwich.
static void set_zone(long offset, int daylight) {
    char standard[17] = {0};
    char summer[17] = "DST";
    char zone[40] = {0};
    if (offset % 3600) {
        snprintf(standard, sizeof standard, "UTC%ld:%02u:%02u", offset / 3600, static_cast<unsigned>(labs((offset % 3600) / 60)), static_cast<unsigned>(labs(offset % 60)));
    } else {
        snprintf(standard, sizeof standard, "UTC%ld", offset / 3600);
    }
    if (daylight != 3600) {
        long shifted = offset - daylight;
        if (shifted % 3600) {
            snprintf(summer, sizeof summer, "DST%ld:%02u:%02u", shifted / 3600, static_cast<unsigned>(labs((shifted % 3600) / 60)), static_cast<unsigned>(labs(shifted % 60)));
        } else {
            snprintf(summer, sizeof summer, "DST%ld", shifted / 3600);
        }
    }
    snprintf(zone, sizeof zone, "%s%s", standard, summer);
    setenv("TZ", zone, 1);
    tzset();
}

extern "C" void configTime(long gmtOffset_sec, int daylightOffset_sec, const char *server1, const char *server2, const char *server3) {
    (void)server1;
    (void)server2;
    (void)server3;
    hour_wanted = true;
    set_zone(-gmtOffset_sec, daylightOffset_sec);
    if (WiFi.status() == WL_CONNECTED) {
        kislap_time_sync();
    }
}

extern "C" void configTzTime(const char *tz, const char *server1, const char *server2, const char *server3) {
    (void)server1;
    (void)server2;
    (void)server3;
    hour_wanted = true;
    setenv("TZ", tz ? tz : "UTC0", 1);
    tzset();
    if (WiFi.status() == WL_CONNECTED) {
        kislap_time_sync();
    }
}

extern "C" bool getLocalTime(struct tm *info, uint32_t ms) {
    uint32_t began = millis();
    time_t now;
    while (millis() - began <= ms) {
        time(&now);
        localtime_r(&now, info);
        // A year that is not the chip's first means the hour has come.
        if (info->tm_year > 2016 - 1900) {
            return true;
        }
        delay(10);
    }
    return false;
}
