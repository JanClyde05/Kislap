// Where a sketch starts: `setup` once, and then `loop` for as long as the chip has power.
#include "Arduino.h"

void serialEvent(void) __attribute__((weak));
void serialEventRun(void) __attribute__((weak));

void serialEventRun(void) {
    if (serialEvent && Serial.available()) {
        serialEvent();
    }
}

int main(void) {
    initArduino();
    setup();
    for (;;) {
        loop();
        if (serialEventRun) {
            serialEventRun();
        }
        // The chip is told that one turn of the loop is over.
        kislap_call(KISLAP_LOOP_DONE, 0, 0, 0, 0, 0, 0);
    }
    return 0;
}
