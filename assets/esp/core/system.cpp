// What Espressif's framework gives a sketch besides the pins: the clock in microseconds,
// timers, the chip's own noise, restarts, and the tasks of the system under it.
#include <malloc.h>

#include "Arduino.h"
#include "esp_err.h"
#include "esp_system.h"
#include "esp_timer.h"

extern "C" {

int64_t esp_timer_get_time(void) {
    return (int64_t)kislap_micros();
}

esp_err_t esp_timer_init(void) {
    return ESP_OK;
}

struct esp_timer {
    long slot;
    bool active;
    bool periodic;
    esp_timer_cb_t callback;
    void *argument;
};

// The chip calls this when a timer has run out: one that runs once is then over.
static void timer_fired(void *made) {
    esp_timer *timer = static_cast<esp_timer *>(made);
    if (!timer->periodic) {
        timer->active = false;
    }
    timer->callback(timer->argument);
}

esp_err_t esp_timer_create(const esp_timer_create_args_t *arguments, esp_timer_handle_t *handle) {
    if (!arguments || !handle || !arguments->callback) {
        return ESP_ERR_INVALID_ARG;
    }
    esp_timer *timer = static_cast<esp_timer *>(calloc(1, sizeof(esp_timer)));
    if (!timer) {
        return ESP_ERR_NO_MEM;
    }
    timer->callback = arguments->callback;
    timer->argument = arguments->arg;
    timer->slot = kislap_call(KISLAP_TIMER_CREATE, (long)timer_fired, (long)timer, 0, 0, 0, 0);
    *handle = timer;
    return ESP_OK;
}

static esp_err_t timer_start(esp_timer_handle_t timer, uint64_t microseconds, bool periodic) {
    if (!timer) {
        return ESP_ERR_INVALID_ARG;
    }
    if (timer->active) {
        return ESP_ERR_INVALID_STATE;
    }
    timer->periodic = periodic;
    timer->active = true;
    kislap_call(KISLAP_TIMER_START, timer->slot, (long)(uint32_t)microseconds, (long)(uint32_t)(microseconds >> 32), periodic, 0, 0);
    return ESP_OK;
}

esp_err_t esp_timer_start_once(esp_timer_handle_t timer, uint64_t microseconds) {
    return timer_start(timer, microseconds, false);
}

esp_err_t esp_timer_start_periodic(esp_timer_handle_t timer, uint64_t microseconds) {
    return timer_start(timer, microseconds, true);
}

esp_err_t esp_timer_stop(esp_timer_handle_t timer) {
    if (!timer) {
        return ESP_ERR_INVALID_ARG;
    }
    if (!timer->active) {
        return ESP_ERR_INVALID_STATE;
    }
    timer->active = false;
    kislap_call(KISLAP_TIMER_STOP, timer->slot, 0, 0, 0, 0, 0);
    return ESP_OK;
}

esp_err_t esp_timer_restart(esp_timer_handle_t timer, uint64_t microseconds) {
    if (!timer || !timer->active) {
        return ESP_ERR_INVALID_STATE;
    }
    kislap_call(KISLAP_TIMER_START, timer->slot, (long)(uint32_t)microseconds, (long)(uint32_t)(microseconds >> 32), timer->periodic, 0, 0);
    return ESP_OK;
}

esp_err_t esp_timer_delete(esp_timer_handle_t timer) {
    if (!timer) {
        return ESP_ERR_INVALID_ARG;
    }
    if (timer->active) {
        return ESP_ERR_INVALID_STATE;
    }
    kislap_call(KISLAP_TIMER_DELETE, timer->slot, 0, 0, 0, 0, 0);
    free(timer);
    return ESP_OK;
}

bool esp_timer_is_active(esp_timer_handle_t timer) {
    return timer && timer->active;
}

void esp_restart(void) {
    kislap_call(KISLAP_RESTART, 0, 0, 0, 0, 0, 0);
    for (;;) {
    }
}

esp_reset_reason_t esp_reset_reason(void) {
    return kislap_call(KISLAP_CHIP_INFO, KISLAP_INFO_CRASHES, 0, 0, 0, 0, 0) ? ESP_RST_PANIC : ESP_RST_POWERON;
}

uint32_t esp_get_free_heap_size(void) {
    struct mallinfo info = mallinfo();
    return (uint32_t)info.fordblks + (uint32_t)kislap_call(KISLAP_HEAP_LEFT, 0, 0, 0, 0, 0, 0);
}

uint32_t esp_get_minimum_free_heap_size(void) {
    return esp_get_free_heap_size();
}

uint32_t esp_random(void) {
    return (uint32_t)kislap_call(KISLAP_RANDOM, 0, 0, 0, 0, 0, 0);
}

void esp_fill_random(void *buffer, size_t length) {
    uint8_t *to = static_cast<uint8_t *>(buffer);
    while (length) {
        uint32_t value = esp_random();
        for (int i = 0; i < 4 && length; ++i, --length) {
            *to++ = (uint8_t)(value >> (8 * i));
        }
    }
}

esp_err_t esp_read_mac(uint8_t *mac, esp_mac_type_t type) {
    kislap_call(KISLAP_CHIP_INFO, KISLAP_INFO_MAC, (long)mac, 6, 0, 0, 0);
    // The other addresses of the chip follow its first, as they do from the factory.
    if (type == ESP_MAC_WIFI_SOFTAP) {
        mac[5] += 1;
    } else if (type == ESP_MAC_BT) {
        mac[5] += 2;
    }
    return ESP_OK;
}

esp_err_t esp_efuse_mac_get_default(uint8_t *mac) {
    return esp_read_mac(mac, ESP_MAC_BASE);
}

const char *esp_get_idf_version(void) {
    return "v5.5.1";
}

const char *esp_err_to_name(esp_err_t code) {
    switch (code) {
        case ESP_OK: return "ESP_OK";
        case ESP_FAIL: return "ESP_FAIL";
        case ESP_ERR_NO_MEM: return "ESP_ERR_NO_MEM";
        case ESP_ERR_INVALID_ARG: return "ESP_ERR_INVALID_ARG";
        case ESP_ERR_INVALID_STATE: return "ESP_ERR_INVALID_STATE";
        case ESP_ERR_INVALID_SIZE: return "ESP_ERR_INVALID_SIZE";
        case ESP_ERR_NOT_FOUND: return "ESP_ERR_NOT_FOUND";
        case ESP_ERR_NOT_SUPPORTED: return "ESP_ERR_NOT_SUPPORTED";
        case ESP_ERR_TIMEOUT: return "ESP_ERR_TIMEOUT";
        default: return "UNKNOWN ERROR";
    }
}

void kislap_error_check(esp_err_t code, const char *file, int line) {
    if (code == ESP_OK) {
        return;
    }
    static char said[200];
    snprintf(said, sizeof said, "ESP_ERROR_CHECK failed: esp_err_t 0x%x (%s) at %s:%d", code, esp_err_to_name(code), file, line);
    kislap_call(KISLAP_ABORT, (long)said, 0, 0, 0, 0, 0);
    for (;;) {
    }
}

// The tick of the system is a millisecond.
void vTaskDelay(TickType_t ticks) {
    delay(ticks);
}

BaseType_t xTaskDelayUntil(TickType_t *previous, TickType_t increment) {
    TickType_t wake = *previous + increment;
    TickType_t now = (TickType_t)millis();
    *previous = wake;
    if ((int32_t)(wake - now) > 0) {
        delay(wake - now);
        return pdTRUE;
    }
    return pdFALSE;
}

void vTaskDelayUntil(TickType_t *previous, TickType_t increment) {
    xTaskDelayUntil(previous, increment);
}

TickType_t xTaskGetTickCount(void) {
    return (TickType_t)millis();
}

TickType_t xTaskGetTickCountFromISR(void) {
    return (TickType_t)millis();
}

BaseType_t xPortGetCoreID(void) {
    return 0;
}

extern void kislap_task_start(void);

BaseType_t xTaskCreatePinnedToCore(TaskFunction_t function, const char *name, uint32_t stack, void *argument, UBaseType_t priority, TaskHandle_t *handle, BaseType_t core) {
    (void)name;
    (void)priority;
    (void)core;
    if (stack < 2048) {
        stack = 2048;
    }
    // Room for what printing needs, which is more here than on the chip.
    stack += 4096;
    uint8_t *memory = static_cast<uint8_t *>(malloc(stack));
    if (!memory) {
        return pdFAIL;
    }
    uintptr_t top = (reinterpret_cast<uintptr_t>(memory) + stack) & ~static_cast<uintptr_t>(15);
    long task = kislap_call(KISLAP_TASK_CREATE, (long)function, (long)argument, (long)top, (long)memory, 0, 0);
    if (task <= 0) {
        free(memory);
        return pdFAIL;
    }
    if (handle) {
        *handle = reinterpret_cast<TaskHandle_t>(task);
    }
    return pdPASS;
}

BaseType_t xTaskCreate(TaskFunction_t function, const char *name, uint32_t stack, void *argument, UBaseType_t priority, TaskHandle_t *handle) {
    return xTaskCreatePinnedToCore(function, name, stack, argument, priority, handle, tskNO_AFFINITY);
}

BaseType_t xTaskCreateUniversal(TaskFunction_t function, const char *name, uint32_t stack, void *argument, UBaseType_t priority, TaskHandle_t *handle, BaseType_t core) {
    return xTaskCreatePinnedToCore(function, name, stack, argument, priority, handle, core);
}

void vTaskDelete(TaskHandle_t task) {
    kislap_call(KISLAP_TASK_DELETE, (long)task, 0, 0, 0, 0, 0);
}

TaskHandle_t xTaskGetCurrentTaskHandle(void) {
    return reinterpret_cast<TaskHandle_t>(kislap_call(KISLAP_TASK_CURRENT, 0, 0, 0, 0, 0, 0));
}

UBaseType_t uxTaskGetStackHighWaterMark(TaskHandle_t task) {
    (void)task;
    return 2048;
}

UBaseType_t uxTaskPriorityGet(TaskHandle_t task) {
    (void)task;
    return 1;
}

void vTaskPrioritySet(TaskHandle_t task, UBaseType_t priority) {
    (void)task;
    (void)priority;
}

void vTaskSuspend(TaskHandle_t task) {
    kislap_call(KISLAP_TASK_WAIT, (long)task, 2, 0, 0, 0, 0);
}

void vTaskResume(TaskHandle_t task) {
    kislap_call(KISLAP_TASK_NOTIFY, (long)task, 2, 0, 0, 0, 0);
}

BaseType_t xTaskNotifyGive(TaskHandle_t task) {
    kislap_call(KISLAP_TASK_NOTIFY, (long)task, 1, 0, 0, 0, 0);
    return pdPASS;
}

void vTaskNotifyGiveFromISR(TaskHandle_t task, BaseType_t *woken) {
    kislap_call(KISLAP_TASK_NOTIFY, (long)task, 1, 0, 0, 0, 0);
    if (woken) {
        *woken = pdFALSE;
    }
}

uint32_t ulTaskNotifyTake(BaseType_t clear, TickType_t wait) {
    uint64_t deadline = wait == portMAX_DELAY ? UINT64_MAX : kislap_micros() + (uint64_t)wait * 1000;
    return (uint32_t)kislap_call(KISLAP_TASK_WAIT, 0, clear ? 1 : 0, (long)(uint32_t)deadline, (long)(uint32_t)(deadline >> 32), 0, 0);
}

}  // extern "C"
