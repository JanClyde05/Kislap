// A button and a light, for an ATtiny85. A push button between pin 4 (leg 3) and ground
// switches the light on pin 3 (leg 2) over each time it is pressed.
const int button = 4;
const int light = 3;
bool lit = false;
bool was_down = false;

void setup() {
  pinMode(button, INPUT_PULLUP);
  pinMode(light, OUTPUT);
}

void loop() {
  bool down = digitalRead(button) == LOW;
  if (down && !was_down) {
    lit = !lit;
    digitalWrite(light, lit ? HIGH : LOW);
  }
  was_down = down;
  delay(10);
}
