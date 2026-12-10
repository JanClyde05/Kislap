// A knob here, a light there: this end. Ten times a second it reads the knob on A0 and
// sends what it reads to the other board, by an nRF24L01+. The light on pin 3 is on for
// as long as its packets are answered.
//
// The radio: VCC to 3.3 V and never to 5 V, GND to ground, CE to pin 9, CSN to pin 10,
// SCK to pin 13, MOSI to pin 11, MISO to pin 12. Its pin IRQ is not needed.
// The library is NRFLite, by Dave Parson.

#include <SPI.h>
#include <NRFLite.h>

const uint8_t THIS_RADIO = 1;
const uint8_t OTHER_RADIO = 0;
const uint8_t PIN_CE = 9;
const uint8_t PIN_CSN = 10;
const uint8_t PIN_ANSWERED = 3;
// Channel 76 is 2476 MHz: inside the band that needs no licence, which ends at 2483.5 MHz,
// and above the Wi-Fi channels 1 to 11, which end at 2473 MHz.
const uint8_t CHANNEL = 76;

// What goes over the air: nine bytes.
struct Packet {
  uint8_t from;      // which radio sent it
  uint16_t knob;     // 0 to 1023
  uint32_t number;   // how many were sent before it
  uint16_t lost;     // how many of those were not answered
};

NRFLite radio;
Packet packet;

void setup() {
  Serial.begin(115200);
  pinMode(PIN_ANSWERED, OUTPUT);
  if (!radio.init(THIS_RADIO, PIN_CE, PIN_CSN, NRFLite::BITRATE1MBPS, CHANNEL)) {
    Serial.println("The radio does not answer: look at its supply and at its wires.");
    while (true) {
    }
  }
  packet.from = THIS_RADIO;
  Serial.println("Sending the knob on channel 76, a million bits a second.");
}

void loop() {
  packet.knob = analogRead(A0);
  // send() waits until the other radio has answered, or until this one has given up.
  bool answered = radio.send(OTHER_RADIO, &packet, sizeof(packet));
  digitalWrite(PIN_ANSWERED, answered);
  Serial.print(packet.number);
  Serial.print(": knob ");
  Serial.print(packet.knob);
  Serial.println(answered ? ", answered" : ", no answer");
  packet.number++;
  if (!answered) {
    packet.lost++;
  }
  delay(100);
}
