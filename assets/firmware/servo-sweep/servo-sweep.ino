// A servo that goes to and fro: from 0 to 180 degrees a degree at a time, and back.
// Each step waits 15 thousandths of a second, so one way takes 2.7 seconds, which is far
// slower than the servo can go: it follows.
//
// The servo is on pin 9, and has a supply of its own.
#include <Servo.h>

Servo servo;

void setup() {
  servo.attach(9);
}

void loop() {
  for (int angle = 0; angle <= 180; angle++) {
    servo.write(angle);
    delay(15);
  }
  for (int angle = 180; angle >= 0; angle--) {
    servo.write(angle);
    delay(15);
  }
}
