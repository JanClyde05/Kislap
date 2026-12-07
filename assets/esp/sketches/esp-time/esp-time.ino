// The hour, from a time server: a board with no clock of its own asks the network.
//
// It joins the Wi-Fi, names a time server and how far Manila is from Greenwich (eight
// hours ahead), and from then on knows the date and the time. In Kislap the hour comes
// from the clock of this computer, with or without the internet.

#include <WiFi.h>
#include <time.h>

const char *ssid = "Kislap";
const char *password = "";

const long hoursAhead = 8;       // the Philippines: eight hours ahead of Greenwich
const int summerShift = 0;       // no summer time here

void setup() {
  Serial.begin(115200);
  WiFi.mode(WIFI_STA);
  WiFi.begin(ssid, password);
  Serial.println();
  Serial.print("Joining ");
  Serial.print(ssid);
  while (WiFi.status() != WL_CONNECTED) {
    delay(250);
    Serial.print(".");
  }
  Serial.println();

  configTime(hoursAhead * 3600, summerShift, "pool.ntp.org");

  struct tm now;
  if (getLocalTime(&now)) {
    Serial.println(&now, "The hour has come: %A, %d %B %Y, %H:%M:%S");
  } else {
    Serial.println("No time server answered");
  }
}

void loop() {
  struct tm now;
  if (getLocalTime(&now)) {
    Serial.println(&now, "%H:%M:%S");
  }
  delay(1000);
}
