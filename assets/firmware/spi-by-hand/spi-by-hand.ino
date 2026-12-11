// The four-wire bus, made by hand.
//
// An nRF24L01+ is asked for some of its registers and has its channel set with nothing
// but digitalWrite and digitalRead: no library, and not the part of the chip that is
// made for this bus. It is the eight beats a library makes, one at a time: put a bit on
// the wire out, raise the clock, read the wire back, lower the clock. A scope on SCK and
// MOSI shows every one of them.
//
// CE on pin 9, CSN on 10, SCK on 13, MOSI on 11, MISO on 12: where the other radio
// sketches have them, so that it runs on their circuits. A bus that is made by hand does
// not need those pins. Any five will do: change the numbers, and move the wires.

#ifdef OTHER_PINS
const byte CE = 8, CSN = 7, CLOCK = 4, DATA_OUT = 5, DATA_IN = 6;
#else
const byte CE = 9, CSN = 10, CLOCK = 13, DATA_OUT = 11, DATA_IN = 12;
#endif

// One byte out and one byte back, the high bit first.
byte exchange(byte out) {
  byte back = 0;
  for (int bit = 7; bit >= 0; bit--) {
    digitalWrite(DATA_OUT, (out >> bit) & 1);
    digitalWrite(CLOCK, HIGH);
    back = (back << 1) | digitalRead(DATA_IN);
    digitalWrite(CLOCK, LOW);
  }
  return back;
}

// A message is everything between the select wire going low and going high again. Its
// first byte says what is wanted: 000 and five bits of a number read that register.
byte readRegister(byte number) {
  digitalWrite(CSN, LOW);
  exchange(number & 0x1F);
  byte value = exchange(0xFF);
  digitalWrite(CSN, HIGH);
  return value;
}

// And 001 with the five bits writes it.
void writeRegister(byte number, byte value) {
  digitalWrite(CSN, LOW);
  exchange(0x20 | (number & 0x1F));
  exchange(value);
  digitalWrite(CSN, HIGH);
}

void say(const char *name, byte value) {
  Serial.print(name);
  Serial.print(" = 0x");
  if (value < 16) {
    Serial.print('0');
  }
  Serial.println(value, HEX);
}

void setup() {
  Serial.begin(9600);
  pinMode(CE, OUTPUT);
  digitalWrite(CE, LOW);
  pinMode(CSN, OUTPUT);
  digitalWrite(CSN, HIGH);
  pinMode(CLOCK, OUTPUT);
  digitalWrite(CLOCK, LOW);
  pinMode(DATA_OUT, OUTPUT);
  pinMode(DATA_IN, INPUT);
  delay(100);  // The radio has to wake.

  // Whatever is asked, the radio gives its status back while the first byte goes out.
  digitalWrite(CSN, LOW);
  byte status = exchange(0xFF);
  digitalWrite(CSN, HIGH);
  say("STATUS", status);
  say("CONFIG", readRegister(0x00));
  say("SETUP_AW", readRegister(0x03));
  say("RF_CH", readRegister(0x05));
  writeRegister(0x05, 76);
  say("RF_CH, after 76 was written to it,", readRegister(0x05));
  if (status == 0x0E) {
    Serial.println("The radio answers.");
  } else {
    Serial.println("Nothing answers. Is the radio wired, and has it its 3.3 V?");
  }
}

void loop() {
}
