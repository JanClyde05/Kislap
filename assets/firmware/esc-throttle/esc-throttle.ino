// A speed controller on pin 9 and a knob on A0: the knob is the throttle of a brushless
// motor. The serial port says what is sent.
//
// A speed controller does nothing until it has seen the throttle at zero. So the program
// sends 1000 microseconds for three seconds before it listens to the knob. After that
// the motor does what the knob says at once: on a real one, have the knob turned down
// and the propeller off while you try it.
#include <Servo.h>

Servo esc;
int sent = 1000;

void setup() {
  Serial.begin(9600);
  // The pulses of a servo, held between 1000 and 2000 microseconds.
  esc.attach(9, 1000, 2000);
  esc.writeMicroseconds(1000);
  Serial.println("Throttle at zero: the controller arms.");
  delay(3000);
  Serial.println("Armed. The knob is the throttle.");
}

void loop() {
  int pulse = map(analogRead(A0), 0, 1023, 1000, 2000);
  // Less than ten microseconds is the knob trembling: it is not sent on.
  if (abs(pulse - sent) >= 10) {
    sent = pulse;
    esc.writeMicroseconds(sent);
    Serial.print(sent);
    Serial.println(" us");
  }
  delay(20);
}
