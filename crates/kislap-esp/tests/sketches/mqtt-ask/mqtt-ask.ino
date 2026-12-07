// For the tests: speaks MQTT through PubSubClient, the library most sketches use, with the
// broker of the air, and says what happened. The sketch `mqtt-hear` listens on another
// board and answers.

#include <WiFi.h>
#include <PubSubClient.h>

WiFiClient wifi;
PubSubClient mqtt(wifi);
int heard = 0;

void onMessage(char *topic, byte *payload, unsigned int length) {
  heard++;
  if (length > 40) {
    Serial.printf("heard %s: %u bytes, from %c to %c\n", topic, length, payload[0], payload[length - 1]);
  } else {
    Serial.printf("heard %s: %.*s\n", topic, (int)length, (const char *)payload);
  }
}

// Runs the client until so many more messages have come, or the time is up.
void listenFor(int count, unsigned long milliseconds) {
  unsigned long began = millis();
  int wanted = heard + count;
  while (heard < wanted && millis() - began < milliseconds) {
    mqtt.loop();
    delay(5);
  }
}

void setup() {
  Serial.begin(115200);
  WiFi.begin("Any Name", "any password");
  while (WiFi.status() != WL_CONNECTED) {
    delay(50);
  }
  mqtt.setCallback(onMessage);
  Serial.printf("state before: %d\n", mqtt.state());

  // An address of the network that nobody has.
  mqtt.setServer(IPAddress(10, 77, 0, 99), 1883);
  unsigned long began = millis();
  bool joined = mqtt.connect("ask");
  Serial.printf("nobody there: %d state %d after %lu ms\n", joined, mqtt.state(), millis() - began);

  // The broker: with a name and a password, which it does not look at, a will that is to
  // be retained, and a keep-alive of two seconds.
  mqtt.setServer("broker.kislap.test", 1883);
  mqtt.setKeepAlive(2);
  joined = mqtt.connect("ask", "student", "secret", "ask/there", 1, true, "no");
  Serial.printf("connect: %d state %d connected %d\n", joined, mqtt.state(), mqtt.connected());
  // Retained first, subscribed to afterwards: it comes at once.
  mqtt.publish("ask/there", "yes", true);
  Serial.printf("subscribe: %d %d\n", mqtt.subscribe("ask/#"), mqtt.subscribe("answer/+/pong", 1));
  listenFor(1, 1000);

  // Its own hello comes back, and the other board answers it.
  Serial.printf("publish: %d\n", mqtt.publish("ask/hello", "world"));
  listenFor(2, 2000);
  mqtt.unsubscribe("ask/#");
  mqtt.publish("ask/unheard", "nobody");
  listenFor(1, 300);
  Serial.printf("heard so far: %d\n", heard);

  // A message longer than the 256 bytes the library keeps room for: it is sent a byte at
  // a time, and heard once the room is made larger.
  Serial.printf("buffer: %u, larger: %d\n", mqtt.getBufferSize(), mqtt.setBufferSize(700));
  mqtt.subscribe("ask/long");
  mqtt.beginPublish("ask/long", 500, false);
  for (int i = 0; i < 500; i++) {
    mqtt.write((uint8_t)('a' + i % 26));
  }
  Serial.printf("long sent: %d\n", mqtt.endPublish());
  listenFor(1, 1000);

  // Five seconds of loop(): the library pings every two seconds, and stays connected.
  began = millis();
  while (millis() - began < 5000) {
    mqtt.loop();
    delay(10);
  }
  Serial.printf("after pings: connected %d state %d\n", mqtt.connected(), mqtt.state());

  // Four seconds without loop(): the broker hears nothing for more than one and a half
  // keep-alives, takes the client for gone and publishes its will.
  delay(4000);
  Serial.printf("after silence: connected %d state %d\n", mqtt.connected(), mqtt.state());

  // Back again, and a goodbye.
  joined = mqtt.connect("ask");
  Serial.printf("again: %d state %d\n", joined, mqtt.state());
  mqtt.disconnect();
  Serial.printf("goodbye: connected %d state %d\n", mqtt.connected(), mqtt.state());
  Serial.println("done");
}

void loop() {
  delay(1000);
}
