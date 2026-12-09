// Two motors on an L298N: forwards, a turn on the spot, backwards.
//
// A pin of the board only says which way and how fast. The L298N passes the current, from
// a supply of the motors' own.
//
//   left motor:   ENA on pin 9, IN1 on pin 8, IN2 on pin 7
//   right motor:  ENB on pin 3, IN3 on pin 5, IN4 on pin 4
//   and the ground of the L298N on the ground of the board
const int ENA = 9, IN1 = 8, IN2 = 7;
const int ENB = 3, IN3 = 5, IN4 = 4;

// One motor at a speed from -255 to 255: below nought it turns backwards, and at nought
// it is let go.
void motor(int enable, int first, int second, int speed) {
  digitalWrite(first, speed > 0 ? HIGH : LOW);
  digitalWrite(second, speed < 0 ? HIGH : LOW);
  analogWrite(enable, abs(speed));
}

void drive(int left, int right, int milliseconds) {
  motor(ENA, IN1, IN2, left);
  motor(ENB, IN3, IN4, right);
  Serial.print("left ");
  Serial.print(left);
  Serial.print("  right ");
  Serial.println(right);
  delay(milliseconds);
}

void setup() {
  const int pins[] = {ENA, IN1, IN2, ENB, IN3, IN4};
  for (int pin : pins) {
    pinMode(pin, OUTPUT);
  }
  Serial.begin(9600);
}

void loop() {
  drive(255, 255, 2000);    // forwards, as fast as it goes
  drive(0, 0, 1000);        // let go
  drive(160, -160, 1500);   // a turn on the spot
  drive(0, 0, 1000);
  drive(-200, -200, 2000);  // backwards, more slowly
  drive(0, 0, 1500);
}
