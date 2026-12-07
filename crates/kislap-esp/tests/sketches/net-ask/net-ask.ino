// For the tests: asks the gateway by HTTP in the three ways sketches do, and the time
// server by a packet of its own, and says what came back.

#include <WiFi.h>
#include <HTTPClient.h>
#include <WiFiUdp.h>

WiFiUDP udp;

void setup() {
  Serial.begin(115200);
  WiFi.onEvent([](WiFiEvent_t event, WiFiEventInfo_t info) {
    if (event == ARDUINO_EVENT_WIFI_STA_GOT_IP) {
      Serial.print("event: got ");
      Serial.println(IPAddress(info.got_ip.ip_info.ip.addr));
    } else if (event == ARDUINO_EVENT_WIFI_STA_DISCONNECTED) {
      Serial.printf("event: lost, reason %d\n", info.wifi_sta_disconnected.reason);
    }
  });
  Serial.printf("status before: %d\n", WiFi.status());
  WiFi.begin("Any Name", "any password");
  unsigned long began = millis();
  while (WiFi.status() != WL_CONNECTED) {
    delay(50);
  }
  Serial.printf("joined after %lu ms as %s, gateway %s, mask %s, rssi %d, ssid %s, channel %d\n", millis() - began, WiFi.localIP().toString().c_str(),
                WiFi.gatewayIP().toString().c_str(), WiFi.subnetMask().toString().c_str(), WiFi.RSSI(), WiFi.SSID().c_str(), (int)WiFi.channel());
  Serial.printf("mac %s hostname %s\n", WiFi.macAddress().c_str(), WiFi.getHostname());

  HTTPClient http;
  http.begin("http://kislap.test/time");
  int code = http.GET();
  Serial.printf("GET /time: %d size %d body %s\n", code, http.getSize(), http.getString().c_str());
  http.end();

  http.begin("http://kislap.test/echo");
  http.addHeader("Content-Type", "text/plain");
  code = http.POST("temperature=25.5");
  Serial.printf("POST /echo: %d body %s\n", code, http.getString().c_str());
  http.end();

  WiFiClient client;
  http.begin(client, "http://kislap.test/nothing-here");
  code = http.GET();
  Serial.printf("GET /nothing-here: %d\n", code);
  http.end();

  http.begin("http://10.77.0.99/");
  http.setConnectTimeout(400);
  began = millis();
  code = http.GET();
  Serial.printf("GET from nobody: %d (%s) after %lu ms\n", code, http.errorToString(code).c_str(), millis() - began);
  http.end();

  bool secure = http.begin("https://kislap.test/time");
  Serial.printf("https begins: %d\n", secure);

  // The hour, asked as the oldest example of Arduino asks it: a packet of 48 bytes.
  udp.begin(2390);
  uint8_t packet[48] = {0};
  packet[0] = 0b11100011;
  udp.beginPacket("pool.ntp.org", 123);
  udp.write(packet, sizeof packet);
  udp.endPacket();
  began = millis();
  int size = 0;
  while (!(size = udp.parsePacket()) && millis() - began < 2000) {
    delay(10);
  }
  if (size >= 48) {
    udp.read(packet, sizeof packet);
    unsigned long since1900 = (unsigned long)packet[40] << 24 | (unsigned long)packet[41] << 16 | (unsigned long)packet[42] << 8 | packet[43];
    Serial.printf("NTP: %d bytes from %s:%u, unix %lu\n", size, udp.remoteIP().toString().c_str(), udp.remotePort(), since1900 - 2208988800UL);
  } else {
    Serial.println("NTP: no answer");
  }

  configTime(8 * 3600, 0, "pool.ntp.org");
  struct tm now;
  if (getLocalTime(&now)) {
    Serial.println(&now, "local time %Y-%m-%d %H:%M:%S");
  }
  Serial.println("done");
}

void loop() {
  delay(1000);
}
