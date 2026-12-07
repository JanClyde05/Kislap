// A second board that copies the light of the first, over the Wi-Fi.
//
// The first board runs the sketch "A web page that switches a light" and calls itself
// light.local. This one asks it for /state twice a second, reads the answer and switches
// its own LED on GPIO 4 to match: two boards that agree, with no wire between them.

#include <WiFi.h>
#include <HTTPClient.h>

const char *ssid = "Kislap";
const char *password = "";
const char *where = "http://light.local/state";

const int LED = 4;
int known = -1;                  // what the other board's light was when last asked

void setup() {
  Serial.begin(115200);
  pinMode(LED, OUTPUT);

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
  Serial.print("On the network as ");
  Serial.println(WiFi.localIP());
}

void loop() {
  HTTPClient http;
  if (http.begin(where)) {
    int code = http.GET();
    if (code == HTTP_CODE_OK) {
      String answer = http.getString();
      int now = answer.indexOf("\"led\":1") >= 0 ? 1 : 0;
      digitalWrite(LED, now ? HIGH : LOW);
      if (now != known) {
        known = now;
        Serial.printf("The other board says its light is %s: mine follows\n", now ? "on" : "off");
      }
    } else if (code > 0) {
      Serial.printf("The other board answered %d\n", code);
    } else {
      Serial.printf("No answer from light.local: %s\n", http.errorToString(code).c_str());
      known = -1;
    }
    http.end();
  }
  delay(500);
}
