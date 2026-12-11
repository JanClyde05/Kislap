// The two-wire bus, made by hand.
//
// Whatever is on the two wires A4 (data) and A5 (clock) is found, and a display there is
// lit, with nothing but pinMode and digitalRead: no Wire library, and not the part of
// the chip that is made for this bus.
//
// Nobody ever drives a wire of this bus high. A pin pulls its wire low by being an
// output that is low, and lets it go by being an input: then the resistors of the bus
// pull the wire up, and anybody else on it may pull it low. That is how what is on the
// bus answers: in the ninth beat of every byte it holds the data wire low.

const byte DATA = A4, CLOCK = A5;

void low(byte pin) {
  pinMode(pin, OUTPUT);  // An output here is low: setup sees to that.
}

void letGo(byte pin) {
  pinMode(pin, INPUT);
}

// A start: the data wire falls while the clock is high.
void start() {
  letGo(DATA);
  letGo(CLOCK);
  low(DATA);
  low(CLOCK);
}

// A stop: it rises while the clock is high.
void stop() {
  low(DATA);
  letGo(CLOCK);
  letGo(DATA);
}

// A byte out, the high bit first, and whether it was answered.
bool send(byte out) {
  for (int bit = 7; bit >= 0; bit--) {
    if ((out >> bit) & 1) {
      letGo(DATA);
    } else {
      low(DATA);
    }
    letGo(CLOCK);
    low(CLOCK);
  }
  letGo(DATA);
  letGo(CLOCK);
  bool answered = digitalRead(DATA) == LOW;
  low(CLOCK);
  return answered;
}

void setup() {
  Serial.begin(9600);
  digitalWrite(DATA, LOW);
  digitalWrite(CLOCK, LOW);
  letGo(DATA);
  letGo(CLOCK);
  delay(100);

  // Every address is called in turn: seven bits of it, and a nought for "I will write".
  byte found = 0;
  for (byte address = 8; address < 120; address++) {
    start();
    bool answered = send(address << 1);
    stop();
    if (answered) {
      Serial.print("0x");
      Serial.print(address, HEX);
      Serial.println(" answers.");
      found = address;
    }
  }
  if (found == 0) {
    Serial.println("Nothing answers. Is it wired, and has it its supply?");
    return;
  }

  // To what answered: commands follow (0x00), switch on (0xAF), light every point (0xA5).
  start();
  send(found << 1);
  send(0x00);
  send(0xAF);
  send(0xA5);
  stop();
  Serial.println("A display there is lit now, every point of it.");
}

void loop() {
}
