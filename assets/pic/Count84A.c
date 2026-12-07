// Count84A: a count on port B of the small chip, the PIC16F84A.
// Each number shows for a quarter of a second, then the lights are dark for a moment.
// This chip has no pins to measure with, so there is nothing to switch off first.
// For a PIC16F84A with a crystal of 20 MHz. Written for Kislap, to be changed.

unsigned short number = 0;

void main() {
  TRISB = 0;              // every pin of port B is an output
  while (1) {
    PORTB = number;
    Delay_ms(250);
    PORTB = 0;
    Delay_ms(100);
    number++;
  }
}
