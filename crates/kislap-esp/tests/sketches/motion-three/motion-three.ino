// For the tests: three MPU-6050 on the two buses of an ESP32-S3. Two share a bus and are
// told apart by their address pins; two have their interrupt lines wired. The sketch finds
// them, counts how fast each really samples (by what gathers in its buffer, and by the
// pulses on its pin), says which way is up, and on "s" streams all three a hundred times a
// second until "q".

#include <Wire.h>

const int SDA0 = 7, SCL0 = 6;      // the first bus: sensors A and C
const int SDA1 = 11, SCL1 = 10;    // the second bus: sensor B
const int ADDRESS_B = 9;           // the address pin of B, held low
const int ADDRESS_C = 5;           // the address pin of C, held high: it answers at 0x69
const int LIGHT_A = 3, LIGHT_B = 12;

struct Sensor {
  char name;
  uint8_t bus;
  uint8_t address;
  int8_t pulsePin;                 // its interrupt line, or -1 when that is not wired
  bool there;
  volatile uint32_t pulses;
  uint32_t pulsesBefore;
  uint32_t gathered;               // samples taken out of its buffer since the last report
  float g[3];
};

Sensor sensors[3] = {
  {'A', 0, 0x68, -1, false, 0, 0, 0, {0, 0, 0}},
  {'B', 1, 0x68, 8, false, 0, 0, 0, {0, 0, 0}},
  {'C', 0, 0x69, 4, false, 0, 0, 0, {0, 0, 0}},
};

void pulseOfB() {
  sensors[1].pulses++;
}

void pulseOfC() {
  sensors[2].pulses++;
}

TwoWire &busOf(const Sensor &sensor) {
  return sensor.bus == 0 ? Wire : Wire1;
}

bool put(const Sensor &sensor, uint8_t reg, uint8_t value) {
  TwoWire &bus = busOf(sensor);
  bus.beginTransmission(sensor.address);
  bus.write(reg);
  bus.write(value);
  return bus.endTransmission() == 0;
}

// Reads so many bytes from a register on. Returns how many came.
size_t get(const Sensor &sensor, uint8_t reg, uint8_t *into, size_t count) {
  TwoWire &bus = busOf(sensor);
  bus.beginTransmission(sensor.address);
  bus.write(reg);
  if (bus.endTransmission(false) != 0) {
    return 0;
  }
  size_t got = bus.requestFrom((uint16_t)sensor.address, count, true);
  for (size_t i = 0; i < got; i++) {
    into[i] = bus.read();
  }
  return got;
}

// The acceleration along the three axes, in g. False when the sensor did not answer.
bool measure(Sensor &sensor) {
  uint8_t raw[6];
  if (get(sensor, 0x3B, raw, 6) != 6) {
    return false;
  }
  for (int axis = 0; axis < 3; axis++) {
    sensor.g[axis] = (int16_t)(raw[2 * axis] << 8 | raw[2 * axis + 1]) / 16384.0f;
  }
  return true;
}

// Takes out of the buffer of a sensor what has gathered there, and counts it.
void gather(Sensor &sensor) {
  uint8_t count[2];
  if (get(sensor, 0x72, count, 2) != 2) {
    return;
  }
  size_t waiting = (size_t)count[0] << 8 | count[1];
  waiting -= waiting % 6;
  sensor.gathered += waiting / 6;
  uint8_t bytes[96];
  while (waiting > 0) {
    size_t piece = waiting > sizeof bytes ? sizeof bytes : waiting;
    if (get(sensor, 0x74, bytes, piece) != piece) {
      return;
    }
    waiting -= piece;
  }
}

const char *upOf(const Sensor &sensor) {
  static const char *names[6] = {"+X", "-X", "+Y", "-Y", "+Z", "-Z"};
  int most = 0;
  for (int axis = 1; axis < 3; axis++) {
    if (fabsf(sensor.g[axis]) > fabsf(sensor.g[most])) {
      most = axis;
    }
  }
  return names[2 * most + (sensor.g[most] < 0 ? 1 : 0)];
}

void stream() {
  Serial.println("#STREAM rate=100 unit=mg");
  uint32_t lines = 0, late = 0, errors = 0;
  uint32_t due = micros();
  while (true) {
    if (Serial.available() && Serial.read() == 'q') {
      break;
    }
    uint32_t now = micros();
    if ((int32_t)(now - due) > 1000) {
      late++;
    }
    Serial.printf("D,%lu,%lu", (unsigned long)lines, (unsigned long)now);
    for (Sensor &sensor : sensors) {
      if (!sensor.there || !measure(sensor)) {
        errors++;
      }
      Serial.printf(",%d,%d,%d", (int)lroundf(sensor.g[0] * 1000), (int)lroundf(sensor.g[1] * 1000), (int)lroundf(sensor.g[2] * 1000));
    }
    Serial.println();
    lines++;
    due += 10000;
    int32_t left = (int32_t)(due - micros());
    if (left > 0) {
      delayMicroseconds(left);
    }
  }
  Serial.printf("#STREAM END lines=%lu late=%lu errors=%lu\n", (unsigned long)lines, (unsigned long)late, (unsigned long)errors);
  // What gathered meanwhile is thrown away, so that the next count begins clean.
  for (Sensor &sensor : sensors) {
    if (sensor.there) {
      put(sensor, 0x6A, 0x44);
      sensor.gathered = 0;
      sensor.pulsesBefore = sensor.pulses;
    }
  }
}

void setup() {
  Serial.begin(115200);
  pinMode(LIGHT_A, OUTPUT);
  pinMode(LIGHT_B, OUTPUT);
  pinMode(ADDRESS_B, OUTPUT);
  digitalWrite(ADDRESS_B, LOW);
  pinMode(ADDRESS_C, OUTPUT);
  digitalWrite(ADDRESS_C, HIGH);
  Wire.begin(SDA0, SCL0, 400000);
  Wire1.begin(SDA1, SCL1, 400000);
  delay(50);

  for (Sensor &sensor : sensors) {
    uint8_t who = 0;
    sensor.there = get(sensor, 0x75, &who, 1) == 1;
    if (!sensor.there) {
      Serial.printf("sensor %c on bus %d at 0x%02X: NO ANSWER\n", sensor.name, sensor.bus, sensor.address);
      continue;
    }
    Serial.printf("sensor %c on bus %d at 0x%02X: answers, says 0x%02X\n", sensor.name, sensor.bus, sensor.address, who);
    put(sensor, 0x6B, 0x01);       // awake, by the clock of its gyroscope
    put(sensor, 0x1A, 0x03);       // its filter on: a thousand measurements a second
    put(sensor, 0x19, 4);          // of which every fifth is kept: 200 a second
    put(sensor, 0x1C, 0x00);       // 2 g at the most: 16 384 counts for one g
    put(sensor, 0x23, 0x08);       // what goes into its buffer: the acceleration
    put(sensor, 0x6A, 0x44);       // the buffer on, and emptied
    put(sensor, 0x38, 0x01);       // a pulse on its pin for every measurement
  }
  attachInterrupt(sensors[1].pulsePin, pulseOfB, RISING);
  attachInterrupt(sensors[2].pulsePin, pulseOfC, RISING);
}

void loop() {
  static uint32_t began = micros();
  static uint32_t gatheredAt = micros();
  if (Serial.available() && Serial.read() == 's') {
    stream();
    began = gatheredAt = micros();
  }
  // Four times a second the buffers are emptied: at 200 samples of six bytes a second
  // one of 1024 bytes is full in less than a second.
  uint32_t now = micros();
  if (now - gatheredAt >= 250000) {
    gatheredAt = now;
    for (Sensor &sensor : sensors) {
      if (sensor.there) {
        gather(sensor);
      }
    }
  }
  if (now - began < 1000000) {
    delay(5);
    return;
  }
  // Once a second: what each sensor reads, and how fast it really samples.
  for (Sensor &sensor : sensors) {
    if (sensor.there) {
      gather(sensor);
    }
  }
  now = micros();
  gatheredAt = now;
  float seconds = (now - began) / 1e6f;
  began = now;
  digitalWrite(LIGHT_A, !digitalRead(LIGHT_A));
  digitalWrite(LIGHT_B, !digitalRead(LIGHT_A));
  Serial.println("---");
  for (Sensor &sensor : sensors) {
    if (!sensor.there || !measure(sensor)) {
      continue;
    }
    Serial.printf("%c  x %+.2f y %+.2f z %+.2f g  up %s  rate by buffer %.1f", sensor.name, sensor.g[0], sensor.g[1], sensor.g[2], upOf(sensor), sensor.gathered / seconds);
    if (sensor.pulsePin >= 0) {
      uint32_t pulses = sensor.pulses;
      Serial.printf("  by pin %.1f", (pulses - sensor.pulsesBefore) / seconds);
      sensor.pulsesBefore = pulses;
    }
    Serial.println();
    sensor.gathered = 0;
  }
}
