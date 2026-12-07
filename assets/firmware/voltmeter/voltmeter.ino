// A voltmeter. The voltage on A0, from 0 to 5 V, in large figures and as a bar, on a display
// on A4 and A5. Put the wiper of a potentiometer on A0, or the middle of any divider.
#include <Wire.h>
#include <Adafruit_GFX.h>
#include <Adafruit_SSD1306.h>

Adafruit_SSD1306 display(128, 64, &Wire, -1);

void setup() {
  display.begin(SSD1306_SWITCHCAPVCC, 0x3C);
  display.setTextColor(SSD1306_WHITE);
}

void loop() {
  int value = analogRead(A0);
  float volts = value * 5.0 / 1023.0;
  display.clearDisplay();
  display.setTextSize(1);
  display.setCursor(0, 0);
  display.print(F("A0 reads "));
  display.print(value);
  display.setTextSize(3);
  display.setCursor(0, 16);
  display.print(volts, 2);
  display.print(F(" V"));
  display.drawRect(0, 50, 128, 12, SSD1306_WHITE);
  display.fillRect(2, 52, map(value, 0, 1023, 0, 124), 8, SSD1306_WHITE);
  display.display();
  delay(100);
}
