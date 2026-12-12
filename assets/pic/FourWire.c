// FourWire: sets the channel of a radio on a four-wire bus, asks it back, and shows the
// answer on port D.
// The bus is made pin by pin: the select wire on RC2, the clock on RC3, the data out on RC5
// and the data back on RB0. The clock rests low. The radio takes a bit as the clock rises
// and puts its next one out as it falls, the highest bit first.
// The radio runs on 3.3 V. Its inputs take the 5 V of this chip. What it gives back is
// 3.3 V at most: that is a one for a pin of port B, and not for a pin of port C.
// For a PIC16F877A with a crystal of 20 MHz. Written for Kislap, to be changed.

// What port C drives. This chip changes one pin of a port by reading the whole port off
// its pins and writing it back: a pin that has not reached its level yet is written back
// wrong. So what the port should be is kept here, and the port is written whole.
char wires;

void wait_a_little() {
  Delay_us(5);
}

// Sends one byte and gives back the byte that came meanwhile.
char exchange(char value) {
  char count;
  char back;
  back = 0;
  for (count = 0; count < 8; count++) {
    if (value & 0x80) {
      wires = wires | 0x20;
    } else {
      wires = wires & 0xDF;
    }
    PORTC = wires;          // the bit stands on the data out
    wait_a_little();
    wires = wires | 0x08;
    PORTC = wires;          // the clock rises: the radio takes the bit
    back = back << 1;
    if (PORTB.F0) {
      back = back | 1;
    }
    wait_a_little();
    wires = wires & 0xF7;
    PORTC = wires;          // the clock falls: the radio puts its next bit out
    value = value << 1;
  }
  return back;
}

void main() {
  char answer;
  wires = 0x04;             // not selected, the clock low
  PORTC = wires;
  TRISC = 0xD3;             // RC2, RC3 and RC5 drive their wires
  TRISB = 0xFF;             // port B listens
  TRISD = 0;                // port D shows the answer
  PORTD = 0;
  Delay_ms(110);            // the radio wakes up
  wires = wires & 0xFB;
  PORTC = wires;            // selected
  exchange(0x25);           // its register 5, the channel, to be written
  exchange(76);             // channel 76: 2476 MHz
  wires = wires | 0x04;
  PORTC = wires;            // let go: now it holds
  wait_a_little();
  wires = wires & 0xFB;
  PORTC = wires;            // selected again
  exchange(0x05);           // its register 5, to be read
  answer = exchange(0xFF);  // what it holds
  wires = wires | 0x04;
  PORTC = wires;
  PORTD = answer;           // 76
  while (1) {
  }
}
