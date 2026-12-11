// For the tests: the four-wire bus made by hand on a board of the ESP32 family. A LoRa
// modem (an SX1278) on the pins the LoRa sketches use is asked for its version, and has
// a register written and read back, with digitalWrite and digitalRead alone: no library,
// and not the part of the chip that is made for this bus.

const int PIN_NSS = 7;
const int PIN_RST = 10;

// One byte out and one byte back, the high bit first.
uint8_t exchange(uint8_t out) {
  uint8_t back = 0;
  for (int bit = 7; bit >= 0; bit--) {
    digitalWrite(MOSI, (out >> bit) & 1);
    digitalWrite(SCK, HIGH);
    back = (back << 1) | digitalRead(MISO);
    digitalWrite(SCK, LOW);
  }
  return back;
}

uint8_t readRegister(uint8_t number) {
  digitalWrite(PIN_NSS, LOW);
  exchange(number & 0x7F);
  uint8_t value = exchange(0x00);
  digitalWrite(PIN_NSS, HIGH);
  return value;
}

void writeRegister(uint8_t number, uint8_t value) {
  digitalWrite(PIN_NSS, LOW);
  exchange(number | 0x80);
  exchange(value);
  digitalWrite(PIN_NSS, HIGH);
}

void say(const char *name, uint8_t value) {
  Serial.print(name);
  Serial.print(" 0x");
  if (value < 16) {
    Serial.print('0');
  }
  Serial.println(value, HEX);
}

void setup() {
  Serial.begin(115200);
  pinMode(PIN_RST, OUTPUT);
  digitalWrite(PIN_RST, HIGH);
  pinMode(PIN_NSS, OUTPUT);
  digitalWrite(PIN_NSS, HIGH);
  pinMode(SCK, OUTPUT);
  digitalWrite(SCK, LOW);
  pinMode(MOSI, OUTPUT);
  pinMode(MISO, INPUT);
  delay(20);
  say("version", readRegister(0x42));
  writeRegister(0x39, 0x34);
  say("sync word", readRegister(0x39));
  writeRegister(0x39, 0x12);
  say("sync word", readRegister(0x39));
  Serial.println("done");
}

void loop() {
  delay(1000);
}
