// A knob and a servo. The knob divides 5 V, and A0 measures what it gives as a number
// from 0 to 1023. Brought down to 0 to 180, that is the angle the servo on pin 9 is sent
// to, and what is written to the serial port.
//
// The servo has a supply of its own: its ground is joined to the ground of the board.
#include <Servo.h>

Servo servo;

void setup() {
  servo.attach(9);
  Serial.begin(9600);
}

void loop() {
  int angle = map(analogRead(A0), 0, 1023, 0, 180);
  servo.write(angle);
  Serial.println(angle);
  delay(20);
}
