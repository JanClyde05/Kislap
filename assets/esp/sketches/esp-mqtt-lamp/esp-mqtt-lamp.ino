// MQTT, the lamp: a board that does what it is told on a topic, and says how it is.
//
// MQTT is how small things talk over a network without knowing each other. Each of them
// connects to a broker. One publishes a message on a topic, which is a name such as
// kislap/lamp/set, and the broker hands it to everyone who subscribed to that topic.
//
// This board subscribes to kislap/lamp/set and switches its LED: "on", "off" or "toggle".
// It publishes what the LED is on kislap/lamp/state, retained, so that whoever comes later
// is told at once. In Kislap the broker is part of the Wi-Fi of the place, and "See the
// broker" in the panel of the board shows every message and lets you publish your own.

#include <WiFi.h>
#include <PubSubClient.h>        // by Nick O'Leary: "PubSubClient" in the Arduino IDE

const char *ssid = "Kislap";     // the name of your Wi-Fi. In Kislap any name is let in
const char *password = "";       // and its password
// The broker. On your own bench: the address of a Raspberry Pi that runs Mosquitto, or a
// broker on the internet such as test.mosquitto.org.
const char *broker = "broker.kislap.test";

const int LED = 4;               // an LED, through a resistor, to ground
bool lit = false;

WiFiClient wifi;
PubSubClient mqtt(wifi);

void show() {
  digitalWrite(LED, lit ? HIGH : LOW);
  // The last "true" is "retained": the broker keeps this message for late comers.
  mqtt.publish("kislap/lamp/state", lit ? "on" : "off", true);
  Serial.printf("The lamp is %s\n", lit ? "on" : "off");
}

// Runs for every message on a topic this board subscribed to.
void onMessage(char *topic, byte *payload, unsigned int length) {
  String said;
  for (unsigned int i = 0; i < length; i++) {
    said += (char)payload[i];
  }
  Serial.printf("%s says \"%s\"\n", topic, said.c_str());
  if (said == "on") {
    lit = true;
  } else if (said == "off") {
    lit = false;
  } else if (said == "toggle") {
    lit = !lit;
  } else {
    Serial.println("That is not on, off or toggle: nothing is done");
    return;
  }
  show();
}

void connect() {
  // A name for this client, and its last will: what the broker publishes for this board
  // if it goes without saying goodbye.
  while (!mqtt.connect("lamp", "kislap/lamp/online", 0, true, "no")) {
    Serial.printf("No broker yet (state %d): trying again in a second\n", mqtt.state());
    delay(1000);
  }
  Serial.println("Connected to the broker as \"lamp\"");
  mqtt.publish("kislap/lamp/online", "yes", true);
  mqtt.subscribe("kislap/lamp/set");
  show();
}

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

  mqtt.setServer(broker, 1883);
  mqtt.setCallback(onMessage);
}

void loop() {
  if (!mqtt.connected()) {
    connect();
  }
  // Reads what has come, and tells the broker now and then that this board is still here.
  mqtt.loop();
}
