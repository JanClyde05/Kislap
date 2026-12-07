// Button: a count on port B every half second, which a button stops and starts.
// The button is between RA0 and ground, with 10 k from RA0 to 5 V: the pin reads 1 until
// the button is pressed.
// For a PIC16F877A with a crystal of 20 MHz. Written for Kislap, to be changed.

unsigned short number = 0;
unsigned short running = 1;
unsigned short before = 1;
unsigned short now;
unsigned short waited;

void main() {
  ADCON1 = 0x06;          // the pins of port A are plain pins, not inputs to measure with
  TRISA = 0x01;           // RA0 listens
  TRISB = 0;              // port B drives the lights
  PORTB = 0;
  while (1) {
    // Half a second, looked at in fifty pieces, so that no press is missed.
    for (waited = 0; waited < 50; waited++) {
      now = PORTA & 0x01;
      if (before == 1 && now == 0) {
        running = !running;   // at the moment it goes down, not while it is held
      }
      before = now;
      Delay_ms(10);
    }
    if (running) {
      number++;
      PORTB = number;
    }
  }
}
