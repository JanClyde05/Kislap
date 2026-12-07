// Blink, for an ATtiny85: the light on pin 3 (the chip's leg 2) goes on for a second and off
// for a second. Pins 0, 1 and 2 are left alone: they are the ones the programmer uses.
void setup() {
  pinMode(3, OUTPUT);
}

void loop() {
  digitalWrite(3, HIGH);
  delay(1000);
  digitalWrite(3, LOW);
  delay(1000);
}
