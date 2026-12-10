// A reading from far away: the end that listens. It prints every packet that comes in by
// LoRa on 433 MHz, with how strong it was and how far above or below the noise, and
// lights pin 3 for a moment. The knob on A0 chooses the spreading factor, 7 to 12: it
// has to be the one the other end sends with.
//
// The radio, a Ra-02: 3V3 to 3.3 V and never to 5 V, GND to ground, NSS to pin 10, RST to
// pin 9, SCK to pin 13, MOSI to pin 11, MISO to pin 12.
// The library is LoRa, by Sandeep Mistry.

#include <SPI.h>
#include <LoRa.h>

const int PIN_NSS = 10;
const int PIN_RST = 9;
const int PIN_DIO0 = 2;
const int PIN_LIGHT = 3;

int spreading = 0;
unsigned long litAt = 0;

void setup() {
  Serial.begin(115200);
  pinMode(PIN_LIGHT, OUTPUT);
  LoRa.setPins(PIN_NSS, PIN_RST, PIN_DIO0);
  if (!LoRa.begin(433E6)) {
    Serial.println("The radio does not answer: look at its supply and at its wires.");
    while (true) {
    }
  }
  LoRa.enableCrc();
}

void loop() {
  int wanted = 7 + (long)analogRead(A0) * 6 / 1024;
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
    Serial.print("\" at ");
    Serial.print(LoRa.packetRssi());
    Serial.print(" dBm, ");
    Serial.print(LoRa.packetSnr());
    Serial.println(" dB against the noise");
    digitalWrite(PIN_LIGHT, HIGH);
    litAt = millis();
  }
  if (millis() - litAt > 300) {
    digitalWrite(PIN_LIGHT, LOW);
  }
  delay(10);
}
