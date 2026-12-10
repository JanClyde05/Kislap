// A knob here, a light there: the other end. It listens with an nRF24L01+ and makes the
// light on pin 3 as bright as the knob of the first board says. Half a second without a
// packet, and the light goes out: the link is down.
//
// The radio: VCC to 3.3 V and never to 5 V, GND to ground, CE to pin 9, CSN to pin 10,
// SCK to pin 13, MOSI to pin 11, MISO to pin 12.
// The library is NRFLite, by Dave Parson.

#include <SPI.h>
#include <NRFLite.h>

const uint8_t THIS_RADIO = 0;
const uint8_t PIN_CE = 9;
const uint8_t PIN_CSN = 10;
const uint8_t PIN_LIGHT = 3;
// Channel 76 is 2476 MHz: inside the band that needs no licence, which ends at 2483.5 MHz,
// and above the Wi-Fi channels 1 to 11, which end at 2473 MHz.
const uint8_t CHANNEL = 76;

struct Packet {
  uint8_t from;
  uint16_t knob;
  uint32_t number;
  uint16_t lost;
};

NRFLite radio;
Packet packet;
unsigned long heardAt = 0;
bool heard = false;

void setup() {
  Serial.begin(115200);
  pinMode(PIN_LIGHT, OUTPUT);
  if (!radio.init(THIS_RADIO, PIN_CE, PIN_CSN, NRFLite::BITRATE1MBPS, CHANNEL)) {
    Serial.println("The radio does not answer: look at its supply and at its wires.");
    while (true) {
    }
  }
  Serial.println("Listening on channel 76, a million bits a second.");
}

void loop() {
  // The radio has answered each packet by itself before the sketch knows of it.
  while (radio.hasData()) {
    radio.readData(&packet);
    analogWrite(PIN_LIGHT, packet.knob >> 2);
    heardAt = millis();
    heard = true;
    Serial.print("From radio ");
    Serial.print(packet.from);
    Serial.print(": knob ");
    Serial.print(packet.knob);
    Serial.print(", packet ");
    Serial.print(packet.number);
    Serial.print(", ");
    Serial.print(packet.lost);
    Serial.println(" lost before it");
  }
  if (heard && millis() - heardAt > 500) {
    heard = false;
    analogWrite(PIN_LIGHT, 0);
    Serial.println("Nothing for half a second: the link is down.");
  }
  delay(5);
}
