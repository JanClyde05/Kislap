// MQTT, the switch: a button that publishes, and a light that follows what the lamp says.
//
// This board does not know the lamp. When its button is pressed it publishes "toggle" on
// kislap/lamp/set, and whoever listens there acts on it. It subscribes to kislap/lamp/state
// and lights its own LED to match, so that the two boards agree with no wire between them.
// Another switch, or a phone, could publish on the same topic: the lamp would not know the
// difference. That is what a broker is for.

#include <WiFi.h>
#include <PubSubClient.h>        // by Nick O'Leary: "PubSubClient" in the Arduino IDE

const char *ssid = "Kislap";     // the name of your Wi-Fi. In Kislap any name is let in
const char *password = "";       // and its password
const char *broker = "broker.kislap.test";

const int BUTTON = 5;            // a button to ground: LOW while it is pressed
const int LED = 4;               // an LED, through a resistor, to ground
bool was = HIGH;
unsigned long changed = 0;

WiFiClient wifi;
PubSubClient mqtt(wifi);

// Runs for every message on kislap/lamp/state.
void onMessage(char *topic, byte *payload, unsigned int length) {
  bool on = length == 2 && payload[0] == 'o' && payload[1] == 'n';
  digitalWrite(LED, on ? HIGH : LOW);
  Serial.printf("The lamp says it is %s\n", on ? "on" : "off");
}

void connect() {
  while (!mqtt.connect("switch")) {
    Serial.printf("No broker yet (state %d): trying again in a second\n", mqtt.state());
    delay(1000);
  }
  Serial.println("Connected to the broker as \"switch\"");
  mqtt.subscribe("kislap/lamp/state");
}

void setup() {
  Serial.begin(115200);
  pinMode(BUTTON, INPUT_PULLUP);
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

  mqtt.setServer(broker, 1883);
  mqtt.setCallback(onMessage);
}

void loop() {
  if (!mqtt.connected()) {
    connect();
  }
  mqtt.loop();

  // The moment the button goes down. A contact bounces for some milliseconds, so a change
  // is only believed when the last one is 30 ms old.
  bool now = digitalRead(BUTTON);
  if (now != was && millis() - changed > 30) {
    was = now;
    changed = millis();
    if (now == LOW) {
      mqtt.publish("kislap/lamp/set", "toggle");
      Serial.println("Pressed: \"toggle\" published on kislap/lamp/set");
    }
  }
}
