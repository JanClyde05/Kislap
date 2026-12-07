// A push button between pin 2 and ground switches the LED on pin 13 over each time it is
// pressed. The pin's own pull-up resistor holds it high while the button is open.
const int button = 2;
const int led = 13;
bool lit = false;
bool was_down = false;

void setup() {
  pinMode(button, INPUT_PULLUP);
  pinMode(led, OUTPUT);
}

void loop() {
  bool down = digitalRead(button) == LOW;
  if (down && !was_down) {
    lit = !lit;
    digitalWrite(led, lit ? HIGH : LOW);
  }
  was_down = down;
  delay(10);
}
