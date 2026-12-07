// Counts what passes an infrared obstacle sensor. The sensor's output is on pin 2: low
// while something is in front of it. The count is shown on a display on A4 and A5, and the
// light on pin 13 is on for as long as something is there.
#include <Wire.h>
#include <Adafruit_GFX.h>
#include <Adafruit_SSD1306.h>

Adafruit_SSD1306 display(128, 64, &Wire, -1);
const int sensor = 2;
const int light = 13;
int count = 0;
bool was_there = false;

void show() {
  display.clearDisplay();
  display.setTextSize(1);
  display.setCursor(0, 0);
  display.print(F("Passed the sensor:"));
  display.setTextSize(4);
  display.setCursor(0, 20);
  display.print(count);
  display.display();
}

void setup() {
  pinMode(sensor, INPUT);
  pinMode(light, OUTPUT);
  display.begin(SSD1306_SWITCHCAPVCC, 0x3C);
  display.setTextColor(SSD1306_WHITE);
  show();
}

void loop() {
  bool there = digitalRead(sensor) == LOW;
  digitalWrite(light, there ? HIGH : LOW);
  if (there && !was_there) {
    count = count + 1;
    show();
  }
  was_there = there;
  delay(20);
}
