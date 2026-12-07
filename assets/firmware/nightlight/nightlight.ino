// A night light as a program. A light sensor and a 10 k resistor make a divider on A0: the
// darker it gets, the higher the voltage. Below the threshold the light on pin 9 is off;
// above it, it fades up the darker it gets. What is read is written to the serial port.
const int sensor = A0;
const int light = 9;
const int threshold = 400;

void setup() {
  pinMode(light, OUTPUT);
  Serial.begin(9600);
}

void loop() {
  int dark = analogRead(sensor);
  int level = 0;
  if (dark > threshold) {
    level = map(dark, threshold, 1023, 20, 255);
  }
  analogWrite(light, level);
  Serial.print("dark = ");
  Serial.print(dark);
  Serial.print("  light = ");
  Serial.println(level);
  delay(200);
}
