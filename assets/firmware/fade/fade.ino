// A knob and a light: the voltage on A0 sets how bright the LED on pin 9 is, and is
// written to the serial port ten times a second.
void setup() {
  pinMode(9, OUTPUT);
  Serial.begin(9600);
}

void loop() {
  int value = analogRead(A0);
  analogWrite(9, value / 4);
  Serial.println(value);
  delay(100);
}
