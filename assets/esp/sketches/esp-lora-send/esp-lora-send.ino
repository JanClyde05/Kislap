// A reading from far away: the end that sends. Every two seconds it sends a line of text
// by LoRa, on 433 MHz, and says how long that was in the air: the blue light of the board
// is lit for exactly that long. The knob on GPIO 0 chooses the spreading factor, 7 to 12:
// the higher, the further it is read and the longer it takes. The other end has to be set
// to the same one.
//
// The radio, a Ra-02, on an ESP32-C3 SuperMini: 3V3 to 3V3, GND to GND, SCK to GPIO 4,
// MISO to GPIO 5, MOSI to GPIO 6, NSS to GPIO 7, RST to GPIO 10, DIO0 to GPIO 3. On
// another board the first three are where that board has its bus.
// The library is LoRa, by Sandeep Mistry.

#include <SPI.h>
#include <LoRa.h>

const int PIN_NSS = 7;
const int PIN_RST = 10;
const int PIN_DIO0 = 3;
const int PIN_KNOB = 0;
const int PIN_LIGHT = 8;   // the blue light of the board: it is lit when this pin is LOW

unsigned long number = 0;
int spreading = 0;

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
    Serial.print("Spreading factor ");
    Serial.println(spreading);
  }
  unsigned long began = millis();
  digitalWrite(PIN_LIGHT, LOW);
  LoRa.beginPacket();
  LoRa.print("reading ");
  LoRa.print(number);
  LoRa.endPacket();
  digitalWrite(PIN_LIGHT, HIGH);
  Serial.print("Sent reading ");
  Serial.print(number);
  Serial.print(": ");
  Serial.print(millis() - began);
  Serial.println(" ms in the air");
  number++;
  delay(2000);
}
