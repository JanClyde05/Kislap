# Libraries that come with Kislap

A sketch for the ESP32 family is compiled with the libraries the Arduino IDE has on the
computer (`Documents/Arduino/libraries`). The few in this folder come with Kislap itself, so
that the sketches built in can be read, changed and compiled again on a computer that has
not installed them. Where the Arduino IDE has a library of the same name, that one is used
and not the one here: it is the one that will be on the real board.

They are other people's work, each under its own licence, and they are here unchanged.

| Library | Version | By | Licence | From |
| --- | --- | --- | --- | --- |
| PubSubClient | 2.8 | Nick O'Leary | MIT (`PubSubClient/LICENSE.txt`) | https://github.com/knolleary/pubsubclient |
| Adafruit GFX Library | 1.12.4 | Adafruit Industries | BSD (`Adafruit_GFX_Library/license.txt`) | https://github.com/adafruit/Adafruit-GFX-Library |
| Adafruit SSD1306 | 2.5.16 | Adafruit Industries | BSD (`Adafruit_SSD1306/license.txt`) | https://github.com/adafruit/Adafruit_SSD1306 |
| Adafruit BusIO | 1.17.4 | Adafruit Industries | MIT (`Adafruit_BusIO/LICENSE`) | https://github.com/adafruit/Adafruit_BusIO |
| WebSockets | 2.7.2 | Markus Sattler | LGPL 2.1 (`WebSockets/LICENSE`) | https://github.com/Links2004/arduinoWebSockets |
| LoRa | 0.8.0 | Sandeep Mistry | MIT (`LoRa/LICENSE`) | https://github.com/sandeepmistry/arduino-LoRa |
| NRFLite | 3.1.2 | Dave Parson | MIT (`NRFLite/LICENSE.md`) | https://github.com/dparson55/NRFLite |

Of each there is what a sketch is compiled with: its code, its fonts, its
`library.properties` and its licence. Its examples and its tools are in the place it is
from.

WebSockets is under the LGPL: whoever hands on a program with it in must let the next person
change the library and build the program again. The sketch of Kislap that uses it is here
with its source (`assets/esp/sketches/esp-socket`), and so is the library, for that reason.

The library most sketches for the nRF24L01+ are written with, RF24, is not here: it is under
the GPL, and Kislap carries nothing under that licence. A sketch that names it is compiled
with the one the Arduino IDE has, and the radio of Kislap answers it as it answers NRFLite.

After a file here has changed, run `python tools/make_esp.py` from the folder `kislap`.
