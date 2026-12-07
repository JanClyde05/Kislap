// A motion sensor on two wires, for any board of the ESP32 family.
//
// The MPU-6050 feels which way is down, and how it is shaken. It is asked over the two-wire
// bus (I2C) with nothing but Wire: the address of the chip, the number of a register, and
// the bytes that are there. This sketch prints the pull of the earth along the three axes
// of the sensor twice a second, says which side is up and how far it is tilted, and lights
// the LED on GPIO 4 when the tilt is more than 30 degrees.
//
// In Kislap: select the sensor and turn it with the sliders of its panel.

#include <Wire.h>

const int SDA_PIN = 7;           // the data wire of the sensor
const int SCL_PIN = 6;           // and its clock
const int LED = 4;               // an LED, through a resistor, to ground
const int SENSOR = 0x68;         // the address of the sensor; 0x69 with its AD0 pin high

// Writes one byte into a register of the sensor.
void put(int reg, int value) {
  Wire.beginTransmission(SENSOR);
  Wire.write(reg);
  Wire.write(value);
  Wire.endTransmission();
}

void setup() {
  Serial.begin(115200);
  pinMode(LED, OUTPUT);
  Wire.begin(SDA_PIN, SCL_PIN);

  // Who is there? Register 0x75 of a real MPU-6050 holds 0x68.
  Wire.beginTransmission(SENSOR);
  Wire.write(0x75);
  Wire.endTransmission(false);
  if (Wire.requestFrom(SENSOR, 1) == 1) {
    Serial.printf("A sensor answers at 0x68 and says it is 0x%02X\n", Wire.read());
  } else {
    Serial.println("No sensor answers at 0x68: look at its four wires and its supply");
  }
  put(0x6B, 0);                  // it is asleep when it gets its supply: this wakes it
  put(0x1C, 0);                  // 2 g at the most, which is 16 384 counts for one g
}

void loop() {
  // Six registers from 0x3B on: X, Y and Z, each in two bytes, the upper first.
  Wire.beginTransmission(SENSOR);
  Wire.write(0x3B);
  Wire.endTransmission(false);
  if (Wire.requestFrom(SENSOR, 6) == 6) {
    float g[3];
    for (int axis = 0; axis < 3; axis++) {
      int16_t counts = Wire.read() << 8 | Wire.read();
      g[axis] = counts / 16384.0;
    }
    // The axis that feels most of the pull is the one that points up or down.
    const char *names[3] = {"X", "Y", "Z"};
    int most = 0;
    for (int axis = 1; axis < 3; axis++) {
      if (fabs(g[axis]) > fabs(g[most])) {
        most = axis;
      }
    }
    // How far its Z is from straight up: 0 degrees lying flat, 90 on its side.
    float length = sqrt(g[0] * g[0] + g[1] * g[1] + g[2] * g[2]);
    float tilt = length > 0.1 ? acos(g[2] / length) * 180.0 / PI : 0;
    digitalWrite(LED, tilt > 30 ? HIGH : LOW);
    Serial.printf("x %+.2f g  y %+.2f g  z %+.2f g  %s%s is up, tilted %.0f degrees\n", g[0], g[1], g[2], g[most] < 0 ? "-" : "+", names[most], tilt);
  } else {
    Serial.println("The sensor did not answer");
  }
  delay(500);
}
