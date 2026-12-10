// A reading from far away: the end that sends. Every two seconds it sends a line of text
// by LoRa, on 433 MHz, and says how long that took. The knob on A0 chooses the spreading
// factor, 7 to 12: the higher, the further it is read and the longer it is in the air.
// The other end has to be set to the same one.
//
// The radio, a Ra-02: 3V3 to 3.3 V and never to 5 V, GND to ground, NSS to pin 10, RST to
// pin 9, SCK to pin 13, MOSI to pin 11, MISO to pin 12. Its pins are made for 3.3 V: on
// a board of 5 V they are driven harder than its sheet allows.
// The library is LoRa, by Sandeep Mistry.

#include <SPI.h>
#include <LoRa.h>

const int PIN_NSS = 10;
const int PIN_RST = 9;
const int PIN_DIO0 = 2;

unsigned long number = 0;
int spreading = 0;

void setup() {
  Serial.begin(115200);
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
    Serial.print("Spreading factor ");
    Serial.println(spreading);
  }
  unsigned long began = millis();
  LoRa.beginPacket();
  LoRa.print("reading ");
  LoRa.print(number);
  LoRa.endPacket();
  Serial.print("Sent reading ");
  Serial.print(number);
  Serial.print(": ");
  Serial.print(millis() - began);
  Serial.println(" ms in the air");
  number++;
  delay(2000);
}
