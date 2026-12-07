// Count: the numbers 0 to 255 on the eight lights of port B, as ones and noughts.
// Each number shows for a quarter of a second, then the lights are dark for a moment.
// For a PIC16F877A with a crystal of 20 MHz. Written for Kislap, to be changed.

unsigned short number = 0;

void main() {
  TRISB = 0;              // every pin of port B is an output
  while (1) {
    PORTB = number;       // RB0 is the ones, RB7 the hundred and twenty-eights
    Delay_ms(250);
    PORTB = 0;
    Delay_ms(100);
    number++;             // after 255 comes 0 again
  }
}
