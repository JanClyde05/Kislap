// For the tests: looks for networks, joins the one the other board makes, and talks to its
// server over a plain stream.

#include <WiFi.h>

void setup() {
  Serial.begin(115200);
  delay(300);
  int found = WiFi.scanNetworks();
  Serial.printf("found %d\n", found);
  for (int i = 0; i < found; i++) {
    Serial.printf("network %s rssi %d channel %d %s\n", WiFi.SSID(i).c_str(), (int)WiFi.RSSI(i), (int)WiFi.channel(i), WiFi.encryptionType(i) == WIFI_AUTH_OPEN ? "open" : "locked");
  }
  WiFi.begin("Board-Net", "wrong-word");
  Serial.printf("wrong password: %d\n", WiFi.waitForConnectResult(8000));
  WiFi.begin("Board-Net", "password1");
  Serial.printf("right password: %d\n", WiFi.waitForConnectResult(8000));
  Serial.printf("i am %s, gateway %s\n", WiFi.localIP().toString().c_str(), WiFi.gatewayIP().toString().c_str());

  WiFiClient client;
  if (!client.connect(WiFi.gatewayIP(), 7000)) {
    Serial.println("no server");
    return;
  }
  client.println("hello");
  Serial.printf("answer: %s\n", client.readStringUntil('\n').c_str());
  client.println("bye");
  Serial.printf("answer: %s\n", client.readStringUntil('\n').c_str());
  delay(50);
  Serial.printf("still connected: %d\n", client.connected());
  client.stop();
  Serial.println("done");
}

void loop() {
  delay(1000);
}
