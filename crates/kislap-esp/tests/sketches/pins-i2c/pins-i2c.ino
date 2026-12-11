// For the tests: the two-wire bus made by hand on a board of the ESP32 family, as open
// drains, on the two pins the sketches of the display and of the motion sensor use.
// Whatever answers is named. A motion sensor (an MPU-6050) is asked who it is, and its
// sleep is read, ended and read again; a display (an SSD1306) is lit, every point of it.

const int DATA = 7;
const int CLOCK = 6;

void low(int pin) {
  digitalWrite(pin, LOW);
}

// An open drain that is set high lets its wire go.
void letGo(int pin) {
  digitalWrite(pin, HIGH);
}

void start() {
  letGo(DATA);
  letGo(CLOCK);
  low(DATA);
  low(CLOCK);
}

void stop() {
  low(DATA);
  letGo(CLOCK);
  letGo(DATA);
}

// A byte out, and whether it was answered.
bool send(uint8_t out) {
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

// A byte in, answered with "another" or with "no more".
uint8_t receive(bool another) {
  uint8_t in = 0;
  letGo(DATA);
  for (int bit = 0; bit < 8; bit++) {
    letGo(CLOCK);
    in = (in << 1) | digitalRead(DATA);
    low(CLOCK);
  }
  if (another) {
    low(DATA);
  } else {
    letGo(DATA);
  }
  letGo(CLOCK);
  low(CLOCK);
  letGo(DATA);
  return in;
}

uint8_t readRegister(uint8_t address, uint8_t number) {
  start();
  send(address << 1);
  send(number);
  start();
  send((address << 1) | 1);
  uint8_t value = receive(false);
  stop();
  return value;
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
  pinMode(DATA, OUTPUT_OPEN_DRAIN);
  pinMode(CLOCK, OUTPUT_OPEN_DRAIN);
  letGo(DATA);
  letGo(CLOCK);
  delay(20);
  for (uint8_t address = 8; address < 120; address++) {
    start();
    bool answered = send(address << 1);
    stop();
    if (!answered) {
      continue;
    }
    say("answers:", address);
    if (address == 0x68 || address == 0x69) {
      say("who am I:", readRegister(address, 0x75));
      say("asleep:", readRegister(address, 0x6B));
      start();
      send(address << 1);
      send(0x6B);
      send(0x00);
      stop();
      say("awake:", readRegister(address, 0x6B));
      // Two registers in a row, each answered with "another" but the last.
      start();
      send(address << 1);
      send(0x75);
      start();
      send((address << 1) | 1);
      uint8_t first = receive(true);
      uint8_t second = receive(false);
      stop();
      say("who, and the next:", first);
      say("the next:", second);
    }
    if (address == 0x3C) {
      start();
      send(address << 1);
      send(0x00);
      send(0xAF);
      send(0xA5);
      stop();
      Serial.println("lit");
    }
  }
  Serial.println("done");
}

void loop() {
  delay(1000);
}
