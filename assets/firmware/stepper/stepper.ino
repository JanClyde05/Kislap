// A stepper that makes one turn, rests, and makes the turn back.
//
// The motor is a 28BYJ-48 on its ULN2003 board, with a supply of its own:
//
//   IN1 to IN4 of the board on pins 8 to 11
//   and the minus of the board on the ground of this one
//
// The library is given the pins as 8, 10, 9, 11. It switches its first and its third pin
// together, and those have to be two coils that are neighbours: IN1 and IN2.
#include <Stepper.h>

// It is sold as 2048 steps a turn. Its gears are 63.68 to one and not 64, so one turn of
// its shaft is 2038 steps.
const int STEPS_A_TURN = 2038;

Stepper motor(STEPS_A_TURN, 8, 10, 9, 11);

// The library leaves two coils on when it has stepped, and a stepper takes its current
// standing still as much as turning. All four pins low let it rest: its gears keep the
// shaft where it is.
void rest() {
  for (int pin = 8; pin <= 11; pin++) {
    digitalWrite(pin, LOW);
  }
}

void setup() {
  // Turns a minute: 12 of them are 408 steps a second. Asked for more than about 19, it
  // does not start at all.
  motor.setSpeed(12);
  Serial.begin(9600);
}

void loop() {
  Serial.println("one turn");
  motor.step(STEPS_A_TURN);
  rest();
  delay(1000);
  Serial.println("and back");
  motor.step(-STEPS_A_TURN);
  rest();
  delay(1000);
}
