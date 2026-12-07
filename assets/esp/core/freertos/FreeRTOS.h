// What sketches use of the system under the Arduino core: its tick, its critical sections
// and its tasks. A tick is a millisecond.
#ifndef KISLAP_FREERTOS_H
#define KISLAP_FREERTOS_H

#include <stddef.h>
#include <stdint.h>

#ifdef __cplusplus
extern "C" {
#endif

typedef uint32_t TickType_t;
typedef int BaseType_t;
typedef unsigned int UBaseType_t;
typedef uint32_t StackType_t;
typedef struct kislap_task *TaskHandle_t;
typedef void (*TaskFunction_t)(void *);

#define pdFALSE ((BaseType_t)0)
#define pdTRUE ((BaseType_t)1)
#define pdPASS pdTRUE
#define pdFAIL pdFALSE
#define errQUEUE_EMPTY ((BaseType_t)0)
#define errQUEUE_FULL ((BaseType_t)0)
#define portMAX_DELAY ((TickType_t)0xffffffffUL)
#define portTICK_PERIOD_MS ((TickType_t)1)
#define portTICK_RATE_MS portTICK_PERIOD_MS
#define configTICK_RATE_HZ 1000
#define configMAX_PRIORITIES 25
#define configMINIMAL_STACK_SIZE 768
#define tskIDLE_PRIORITY 0
#define tskNO_AFFINITY 0x7fffffff
#define pdMS_TO_TICKS(ms) ((TickType_t)(ms))
#define pdTICKS_TO_MS(ticks) ((uint32_t)(ticks))

typedef struct {
    uint32_t owner;
    uint32_t count;
} portMUX_TYPE;
#define portMUX_INITIALIZER_UNLOCKED {0, 0}
#define portMUX_INITIALIZE(mux) ((mux)->count = 0)

void kislap_critical(int enter);
#define portENTER_CRITICAL(mux) kislap_critical(1)
#define portEXIT_CRITICAL(mux) kislap_critical(0)
#define portENTER_CRITICAL_ISR(mux) kislap_critical(1)
#define portEXIT_CRITICAL_ISR(mux) kislap_critical(0)
#define portENTER_CRITICAL_SAFE(mux) kislap_critical(1)
#define portEXIT_CRITICAL_SAFE(mux) kislap_critical(0)
#define taskENTER_CRITICAL(mux) kislap_critical(1)
#define taskEXIT_CRITICAL(mux) kislap_critical(0)
#define portDISABLE_INTERRUPTS() kislap_critical(1)
#define portENABLE_INTERRUPTS() kislap_critical(0)
#define taskDISABLE_INTERRUPTS() kislap_critical(1)
#define taskENABLE_INTERRUPTS() kislap_critical(0)
#define portYIELD_FROM_ISR(...) ((void)0)
#define portYIELD() yield()
#define taskYIELD() yield()

void yield(void);
void vTaskDelay(TickType_t ticks);
void vTaskDelayUntil(TickType_t *previous, TickType_t increment);
BaseType_t xTaskDelayUntil(TickType_t *previous, TickType_t increment);
TickType_t xTaskGetTickCount(void);
TickType_t xTaskGetTickCountFromISR(void);
BaseType_t xTaskCreate(TaskFunction_t function, const char *name, uint32_t stack, void *argument, UBaseType_t priority, TaskHandle_t *handle);
BaseType_t xTaskCreatePinnedToCore(TaskFunction_t function, const char *name, uint32_t stack, void *argument, UBaseType_t priority, TaskHandle_t *handle, BaseType_t core);
BaseType_t xTaskCreateUniversal(TaskFunction_t function, const char *name, uint32_t stack, void *argument, UBaseType_t priority, TaskHandle_t *handle, BaseType_t core);
void vTaskDelete(TaskHandle_t task);
TaskHandle_t xTaskGetCurrentTaskHandle(void);
BaseType_t xPortGetCoreID(void);
UBaseType_t uxTaskGetStackHighWaterMark(TaskHandle_t task);
UBaseType_t uxTaskPriorityGet(TaskHandle_t task);
void vTaskPrioritySet(TaskHandle_t task, UBaseType_t priority);
void vTaskSuspend(TaskHandle_t task);
void vTaskResume(TaskHandle_t task);
BaseType_t xTaskNotifyGive(TaskHandle_t task);
void vTaskNotifyGiveFromISR(TaskHandle_t task, BaseType_t *woken);
uint32_t ulTaskNotifyTake(BaseType_t clear, TickType_t wait);

#ifdef __cplusplus
}
#endif

#endif
