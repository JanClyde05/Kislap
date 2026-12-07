// For the tests: a board that makes a network of its own and serves a plain stream on it,
// one line in, one line out.

#include <WiFi.h>

WiFiServer server(7000);

void setup() {
  Serial.begin(115200);
  WiFi.onEvent([](WiFiEvent_t event) {
    if (event == ARDUINO_EVENT_WIFI_AP_STACONNECTED) {
      Serial.println("event: a guest joined");
    }
  });
  bool made = WiFi.softAP("Board-Net", "password1");
  Serial.printf("softAP %d at %s, named %s\n", made, WiFi.softAPIP().toString().c_str(), WiFi.softAPSSID().c_str());
  server.begin();
}

void loop() {
  WiFiClient client = server.accept();
  if (client) {
    Serial.printf("came from %s\n", client.remoteIP().toString().c_str());
    while (client.connected()) {
      if (client.available()) {
        String line = client.readStringUntil('\n');
        line.trim();
        Serial.printf("heard: %s\n", line.c_str());
        client.print("you said: ");
        client.println(line);
        if (line == "bye") {
          break;
        }
      } else {
        delay(1);
      }
    }
    client.stop();
    Serial.printf("guests: %d\n", WiFi.softAPgetStationNum());
  }
}
