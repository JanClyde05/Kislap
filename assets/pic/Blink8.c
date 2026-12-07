// Blink8: the same Blink, in a project that was told its crystal is 8 MHz.
// Delay_ms counts the instructions that fill a millisecond at that clock. With the crystal
// it was built for, the lights change once a second. With one of 20 MHz they change two
// and a half times as often: the program does not know.
// For a PIC16F877A. Written for Kislap, to be changed.

void main() {
  TRISB = 0;              // every pin of port B is an output
  while (1) {
    PORTB = 0xFF;
    Delay_ms(1000);
    PORTB = 0;
    Delay_ms(1000);
  }
}
