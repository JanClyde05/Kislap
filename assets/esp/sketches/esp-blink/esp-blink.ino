// Blink, for any board of the ESP32 family: the light of the board goes on for half a
// second and off for half a second, and the board says so on its serial port.
//
// LED_BUILTIN is the light each board has of its own: GPIO 2 on an ESP32 DevKit, GPIO 8 on
// an ESP32-C3 SuperMini (lit when the pin is LOW), the coloured light on an ESP32-S3.

unsigned long count = 0;

void setup() {
  Serial.begin(115200);
  pinMode(LED_BUILTIN, OUTPUT);
  Serial.println();
  Serial.printf("Blink on an %s with %d core(s) at %lu MHz\n", ESP.getChipModel(), ESP.getChipCores(), (unsigned long)ESP.getCpuFreqMHz());
}

void loop() {
  digitalWrite(LED_BUILTIN, HIGH);
  Serial.printf("on  %lu\n", count);
  delay(500);
  digitalWrite(LED_BUILTIN, LOW);
  Serial.printf("off %lu\n", count);
  delay(500);
  count++;
}
