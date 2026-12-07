// For the tests: listens at the broker to what the sketch `mqtt-ask` says on another
// board, answers its hello, and says what it heard.

#include <WiFi.h>
#include <PubSubClient.h>

WiFiClient wifi;
PubSubClient mqtt(wifi);

void onMessage(char *topic, byte *payload, unsigned int length) {
  if (length > 40) {
    Serial.printf("heard %s: %u bytes\n", topic, length);
  } else {
    Serial.printf("heard %s: %.*s\n", topic, (int)length, (const char *)payload);
  }
  if (strcmp(topic, "ask/hello") == 0) {
    mqtt.publish("answer/hear/pong", "pong");
  }
}

void setup() {
  Serial.begin(115200);
  WiFi.begin("Any Name", "any password");
  while (WiFi.status() != WL_CONNECTED) {
    delay(50);
  }
  // A broker on the internet, by its name. The internet is switched off, so the broker of
  // the air answers in its place.
  mqtt.setServer("test.mosquitto.org", 1883);
  mqtt.setCallback(onMessage);
  mqtt.setBufferSize(700);
  Serial.printf("connect: %d\n", mqtt.connect("hear"));
  Serial.printf("subscribe: %d\n", mqtt.subscribe("ask/#", 1));
}

void loop() {
  mqtt.loop();
  delay(5);
}
