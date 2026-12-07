// A clock on a small display, for any board of the ESP32 family.
//
// The display is an SSD1306 with 128 by 64 points, on the two-wire bus (I2C). On this family
// any two pins can be that bus: Wire.begin(SDA, SCL) says which. The board joins the Wi-Fi,
// asks a time server for the hour, and writes the time of Manila in large figures, with the
// date over it and a bar under it that fills up with the seconds of the minute.
//
// The display takes its supply from the 3V3 pin. The pins of this family do not stand 5 V,
// and the two resistors on the display pull its wires up to whatever it is supplied with.

#include <WiFi.h>
#include <Wire.h>
#include <Adafruit_GFX.h>        // "Adafruit GFX Library" and "Adafruit SSD1306" in the
#include <Adafruit_SSD1306.h>    // Arduino IDE. Both come with Kislap too

const char *ssid = "Kislap";     // the name of your Wi-Fi. In Kislap any name is let in
const char *password = "";       // and its password

const int SDA_PIN = 7;           // the data wire of the display
const int SCL_PIN = 6;           // and its clock
const int ADDRESS = 0x3C;        // what most of these displays answer to; some to 0x3D

Adafruit_SSD1306 display(128, 64, &Wire, -1);

// A line of small letters under the name, for what the board is doing.
void say(const char *words) {
  display.clearDisplay();
  display.setTextSize(2);
  display.setCursor(0, 0);
  display.print("Kislap");
  display.setTextSize(1);
  display.setCursor(0, 28);
  display.print(words);
  display.display();
}

void setup() {
  Serial.begin(115200);
  Wire.begin(SDA_PIN, SCL_PIN);

  // Is it there? Whoever is addressed on this bus answers, and nobody else does.
  Wire.beginTransmission(ADDRESS);
  if (Wire.endTransmission() != 0) {
    Serial.println("No display answers at 0x3C: look at its four wires");
  }
  display.begin(SSD1306_SWITCHCAPVCC, ADDRESS);
  display.setTextColor(SSD1306_WHITE);
  say("Joining the Wi-Fi");

  WiFi.mode(WIFI_STA);
  WiFi.begin(ssid, password);
  while (WiFi.status() != WL_CONNECTED) {
    delay(250);
  }
  Serial.print("On the network as ");
  Serial.println(WiFi.localIP());
  say("Asking the hour");

  // Manila is eight hours ahead of Greenwich, and has no summer time.
  configTime(8 * 3600, 0, "pool.ntp.org");
}

void loop() {
  struct tm now;
  if (!getLocalTime(&now, 2000)) {
    say("No time server answers");
    return;
  }
  char hour[9];
  char date[12];
  strftime(hour, sizeof hour, "%H:%M:%S", &now);
  strftime(date, sizeof date, "%a %d %b", &now);

  display.clearDisplay();
  display.setTextSize(1);
  display.setCursor(0, 0);
  display.print("Manila");
  // Against the right edge: a small letter is 6 points wide.
  display.setCursor(128 - 6 * (int)strlen(date), 0);
  display.print(date);
  display.setTextSize(2);
  display.setCursor(16, 22);
  display.print(hour);
  // A bar that fills up with the seconds, two points for each.
  display.drawRect(2, 50, 124, 9, SSD1306_WHITE);
  display.fillRect(4, 52, now.tm_sec * 2, 5, SSD1306_WHITE);
  display.display();

  static int last = -1;
  if (now.tm_sec != last) {
    last = now.tm_sec;
    Serial.println(hour);
  }
  delay(200);
}
