// TwoWire: asks a motion sensor on a two-wire bus who it is, and shows its answer on port B.
// The bus is made pin by pin: the clock on RC3 and the data on RC4, each with a resistor up
// to the supply. A pin pulls its wire low while it is an output, and lets it go while it is
// an input: that is all a two-wire bus asks of a pin.
// For a PIC16F877A with a crystal of 20 MHz. Written for Kislap, to be changed.

void wait_a_little() {
  Delay_us(5);
}

// The data falls while the clock is high: every part on the bus listens.
void begin_talking() {
  TRISC.F4 = 1;
  TRISC.F3 = 1;
  wait_a_little();
  TRISC.F4 = 0;
  wait_a_little();
  TRISC.F3 = 0;
  wait_a_little();
}

// The data rises while the clock is high: the bus is free again.
void end_talking() {
  TRISC.F4 = 0;
  wait_a_little();
  TRISC.F3 = 1;
  wait_a_little();
  TRISC.F4 = 1;
  wait_a_little();
}

// Sends one byte, its highest bit first. Gives back 1 when nobody took it.
char send(char value) {
  char count;
  char refused;
  for (count = 0; count < 8; count++) {
    if (value & 0x80) {
      TRISC.F4 = 1;
    } else {
      TRISC.F4 = 0;
    }
    wait_a_little();
    TRISC.F3 = 1;
    wait_a_little();
    TRISC.F3 = 0;
    value = value << 1;
  }
  TRISC.F4 = 1;             // lets the data go: whoever took the byte holds it low
  wait_a_little();
  TRISC.F3 = 1;
  wait_a_little();
  refused = PORTC.F4;
  TRISC.F3 = 0;
  wait_a_little();
  return refused;
}

// Takes one byte, and says that it was the last one wanted.
char take_the_last() {
  char count;
  char value;
  value = 0;
  TRISC.F4 = 1;
  for (count = 0; count < 8; count++) {
    wait_a_little();
    TRISC.F3 = 1;
    wait_a_little();
    value = value << 1;
    if (PORTC.F4) {
      value = value | 1;
    }
    TRISC.F3 = 0;
  }
  wait_a_little();          // the data stays high: no more
  TRISC.F3 = 1;
  wait_a_little();
  TRISC.F3 = 0;
  wait_a_little();
  return value;
}

void main() {
  PORTC = 0;                // what a pin of port C drives while it is an output: low
  TRISC = 0xFF;             // both wires let go
  TRISB = 0;                // port B shows the answer
  PORTB = 0;
  Delay_ms(20);             // the sensor wakes up
  begin_talking();
  send(0xD0);               // the sensor at 0x68, to be written to
  send(0x75);               // its register that says who it is
  begin_talking();          // again, without letting the bus go
  send(0xD1);               // the sensor at 0x68, to be read
  PORTB = take_the_last();  // 0x68
  end_talking();
  while (1) {
  }
}
