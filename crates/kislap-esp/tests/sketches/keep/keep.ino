// For the tests: what a board keeps through a restart, by the two ways sketches keep things.

#include <Preferences.h>
#include <EEPROM.h>

Preferences kept;

void setup() {
  Serial.begin(115200);
  kept.begin("counts", false);
  uint32_t boots = kept.getUInt("boots", 0) + 1;
  kept.putUInt("boots", boots);
  String name = kept.getString("name", "nobody");
  kept.putString("name", "Kisla");
  float level = kept.getFloat("level", -1.0f);
  kept.putFloat("level", 3.25f);
  Serial.printf("boots %lu name %s level %.2f has-name %d has-other %d\n", (unsigned long)boots, name.c_str(), level, kept.isKey("name"), kept.isKey("other"));
  kept.end();

  EEPROM.begin(64);
  uint8_t first = EEPROM.read(0);
  int stored = 0;
  EEPROM.get(4, stored);
  Serial.printf("eeprom first %u stored %d\n", first, stored);
  EEPROM.write(0, first == 0xFF ? 1 : first + 1);
  EEPROM.put(4, 12345);
  EEPROM.commit();
  Serial.println("done");
}

void loop() {
  delay(1000);
}
