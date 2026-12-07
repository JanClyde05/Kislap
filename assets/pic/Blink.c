// Blink: all eight pins of port B on for a second, and off for a second.
// For a PIC16F877A with a crystal of 20 MHz. Written for Kislap, to be changed.

void main() {
  TRISB = 0;              // every pin of port B is an output
  while (1) {
    PORTB = 0xFF;         // all eight on
    Delay_ms(1000);
    PORTB = 0;            // all eight off
    Delay_ms(1000);
  }
}
