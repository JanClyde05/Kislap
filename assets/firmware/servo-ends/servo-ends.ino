// A servo that goes from one end to the other and back, a second and a half for each way,
// and says what it does on the serial port.
//
// On a board that is fed well this writes "The program begins." once, and after it "To
// 180 degrees." and "To 0 degrees." for as long as it runs. Where the first line keeps
// coming back, the board is starting again and again: its supply gives way every time the
// servo moves, and the servo has to be given a supply of its own.
#include <Servo.h>

Servo servo;

void setup() {
  Serial.begin(9600);
  Serial.println("The program begins.");
  // What is said is sent before the servo is asked for anything.
  Serial.flush();
  servo.attach(9);
}

void loop() {
  Serial.println("To 180 degrees.");
  Serial.flush();
  servo.write(180);
  delay(1500);
  Serial.println("To 0 degrees.");
  Serial.flush();
  servo.write(0);
  delay(1500);
}
