// A light that breathes, for an ATtiny85: the light on pin 4 (leg 3) fades up and down.
// The pin is only ever on or off; what changes is how long it is on in each short moment.
void setup() {
  pinMode(4, OUTPUT);
}

void loop() {
  for (int level = 0; level <= 255; level += 5) {
    analogWrite(4, level);
    delay(20);
  }
  for (int level = 255; level >= 0; level -= 5) {
    analogWrite(4, level);
    delay(20);
  }
}
