// A sine wave made of pulses, for any board of the ESP32 family.
//
// A pin of this chip is only ever at 0 V or at 3.3 V. Pulsed 20 000 times a second, with
// each pulse a little longer or shorter than the one before, its average follows any shape
// you like: here a sine wave. A resistor and a capacitor after the pin keep the average and
// let the pulses go: put the scope on both sides of the resistor to see the two.
//
// Type a number into the serial monitor to change how many waves there are in a second.

const int PIN = 5;               // the pulsed pin
const int PULSES = 20000;        // pulses in a second
const int BITS = 10;             // each pulse in 1024 steps
float hertz = 2.0;               // waves in a second
float phase = 0;                 // where in the wave it is: 0 to 1
unsigned long before = 0;

void setup() {
  Serial.begin(115200);
  ledcAttach(PIN, PULSES, BITS);
  Serial.printf("A sine wave of %.1f Hz on GPIO %d. Type another number of waves a second\n", hertz, PIN);
  before = micros();
}

void loop() {
  if (Serial.available()) {
    float wanted = Serial.parseFloat();
    if (wanted >= 0.1 && wanted <= 200) {
      hertz = wanted;
      Serial.printf("Now %.1f Hz\n", hertz);
    } else if (wanted != 0) {
      Serial.println("Between 0.1 and 200 waves a second, please");
    }
    while (Serial.available()) {
      Serial.read();
    }
  }
  // How far the wave has gone since the last turn, by the clock of the chip.
  unsigned long now = micros();
  phase += hertz * (now - before) / 1e6;
  phase -= floor(phase);
  before = now;
  // The middle of the range, and 45 % of it up and down.
  float share = 0.5 + 0.45 * sin(2 * PI * phase);
  ledcWrite(PIN, (uint32_t)(share * ((1 << BITS) - 1)));
  delayMicroseconds(500);
}
