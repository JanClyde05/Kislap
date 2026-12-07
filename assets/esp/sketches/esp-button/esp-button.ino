// The two buttons every board of the family has: BOOT, and the one that resets it.
//
// While a sketch runs, BOOT is a plain button between one pin of the chip and ground:
// GPIO 9 on an ESP32-C3, GPIO 0 on an ESP32 and an ESP32-S3. The pin is held up, so it
// reads HIGH, and LOW while the button is down. Each press here turns the light of the
// board over, and the board counts the presses.
//
// The other button (RST, or EN) stops the chip while it is down. Let go, the sketch starts
// from its beginning: the count is at nothing again.
//
// And the two together: hold BOOT, tap the other, let BOOT go. The chip looks at the BOOT
// pin once as it comes out of reset, finds it low, and waits for a program to be sent
// instead of running this one. That is how an upload that will not start is forced.
//
// In Kislap: hold a button with the mouse, on the board itself or in its panel.

// The core of Espressif names the pin since its version 3.1. For an older one:
#ifndef BOOT_PIN
#if defined(CONFIG_IDF_TARGET_ESP32C3) || defined(CONFIG_IDF_TARGET_ESP32C6)
#define BOOT_PIN 9
#else
#define BOOT_PIN 0
#endif
#endif

// The light of an ESP32-C3 SuperMini is lit when its pin is LOW; the others when HIGH.
#if defined(CONFIG_IDF_TARGET_ESP32C3)
const int LIT = LOW;
#else
const int LIT = HIGH;
#endif

bool lit = false;
int before = HIGH;
unsigned long presses = 0;

void setup() {
  Serial.begin(115200);
  pinMode(BOOT_PIN, INPUT_PULLUP);
  pinMode(LED_BUILTIN, OUTPUT);
  digitalWrite(LED_BUILTIN, !LIT);
  Serial.println();
  Serial.printf("Started. BOOT is on GPIO %d: press it.\n", BOOT_PIN);
}

void loop() {
  int now = digitalRead(BOOT_PIN);
  if (before == HIGH && now == LOW) {
    lit = !lit;
    presses++;
    digitalWrite(LED_BUILTIN, lit ? LIT : !LIT);
    Serial.printf("press %lu: the light is %s\n", presses, lit ? "on" : "off");
  }
  before = now;
  // The contacts of a real button bounce for a few thousandths of a second: by looking
  // only a hundred times a second, the sketch never sees it.
  delay(10);
}
