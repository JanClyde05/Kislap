// A reading from far away: the end that listens. It prints every packet that comes in by
// LoRa on 433 MHz, with how strong it was and how far it stood above or below the noise,
// and lights the blue light of the board for a moment. The knob on GPIO 0 chooses the
// spreading factor, 7 to 12: it has to be the one the other end sends with.
//
// The radio, a Ra-02, on an ESP32-C3 SuperMini: 3V3 to 3V3, GND to GND, SCK to GPIO 4,
// MISO to GPIO 5, MOSI to GPIO 6, NSS to GPIO 7, RST to GPIO 10, DIO0 to GPIO 3.
// The library is LoRa, by Sandeep Mistry.

#include <SPI.h>
#include <LoRa.h>

const int PIN_NSS = 7;
const int PIN_RST = 10;
const int PIN_DIO0 = 3;
const int PIN_KNOB = 0;
const int PIN_LIGHT = 8;   // the blue light of the board: it is lit when this pin is LOW

int spreading = 0;
unsigned long litAt = 0;

void setup() {
  Serial.begin(115200);
  pinMode(PIN_LIGHT, OUTPUT);
  digitalWrite(PIN_LIGHT, HIGH);
  LoRa.setPins(PIN_NSS, PIN_RST, PIN_DIO0);
  while (!LoRa.begin(433E6)) {
    Serial.println("The radio does not answer: look at its supply and at its wires.");
    delay(2000);
  }
  LoRa.enableCrc();
}

void loop() {
  int wanted = 7 + analogRead(PIN_KNOB) * 6 / 4096;
  if (wanted != spreading) {
    spreading = wanted;
    LoRa.setSpreadingFactor(spreading);
    Serial.print("Listening with a spreading factor of ");
    Serial.println(spreading);
  }
  int length = LoRa.parsePacket();
  if (length > 0) {
    Serial.print("\"");
    while (LoRa.available()) {
      Serial.print((char)LoRa.read());
    }
    // Two short lines for each packet: they fit the serial monitor as they are.
    Serial.print("\" came in at ");
    Serial.print(LoRa.packetRssi());
    Serial.println(" dBm,");
    Serial.print("  ");
    Serial.print(LoRa.packetSnr());
    Serial.println(" dB against the noise.");
    digitalWrite(PIN_LIGHT, LOW);
    litAt = millis();
  }
  if (millis() - litAt > 300) {
    digitalWrite(PIN_LIGHT, HIGH);
  }
  delay(10);
}
