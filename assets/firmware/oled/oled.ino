// A small screen on the two-wire bus (SDA on A4, SCL on A5), with the Adafruit library that
// most projects use. It writes a name and how long the board has been on, and draws a wave
// that moves, one point at a time.
#include <Wire.h>
#include <Adafruit_GFX.h>
#include <Adafruit_SSD1306.h>

Adafruit_SSD1306 display(128, 64, &Wire, -1);
int shift = 0;

void setup() {
  display.begin(SSD1306_SWITCHCAPVCC, 0x3C);
  display.setTextColor(SSD1306_WHITE);
}

void loop() {
  display.clearDisplay();
  display.setTextSize(2);
  display.setCursor(0, 0);
  display.print(F("Kislap"));
  display.setTextSize(1);
  display.setCursor(0, 21);
  display.print(F("on for "));
  display.print(millis() / 1000.0, 1);
  display.print(F(" s"));
  for (int x = 0; x < 128; x++) {
    int y = 48 + (int)(13.0 * sin((x + shift) * 0.098));
    display.drawPixel(x, y, SSD1306_WHITE);
  }
  display.display();
  shift = shift + 4;
}
