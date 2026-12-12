# What every circuit that comes with Kislap gives

Written by `tools/figures_ledger.py` from a run of the test of
`crates/kislap-app/src/gives.rs`. Do not edit it by hand.

Each circuit of the menu is left to itself for a while and then watched for a while of its
own time, with 400 looks at it, evenly apart. For every wire that two pins or more are on,
the page has the least, the mean and the most it stood at, and for the circuit the heat its
parts gave off. A wire goes by the label on it, and where it has none by the pin on it that
comes first in the alphabet.

Nothing here says that a figure is right: the sums do that (`docs/CALCULATIONS.md`). It says
what the figure was, so that a change which moves it is seen. The regular check holds every
figure of a run against this page, to one in its last place. A figure that moved needs its
reason before the page is written again, and the reasons are at the end of the page.

68 circuits, 362 wires, 1290 figures.

## esp-blink: ESP32: a first sketch

Left to itself for 100.0 ms, then watched for 2.000 s.

| The wire | Least | Mean | Most |
|---|---|---|---|
| LED1 anode | 0.010 V | 0.894 V | 1.777 V |
| R1 B | 0.010 V | 1.563 V | 3.117 V |
| The heat of its parts | 116.8 mW | 131.2 mW | 145.6 mW |

## esp-button: ESP32: the two buttons of the board

Left to itself for 100.0 ms, then watched for 2.000 s.

| The wire | Least | Mean | Most |
|---|---|---|---|
| The heat of its parts | 115.2 mW | 115.2 mW | 115.2 mW |

## esp-web: ESP32: a web page that switches a light

Left to itself for 100.0 ms, then watched for 2.000 s.

| The wire | Least | Mean | Most |
|---|---|---|---|
| LED1 anode | 98 nV | 99 nV | 99 nV |
| R1 A | 98 nV | 99 nV | 99 nV |
| The heat of its parts | 0.420 W | 0.544 W | 1.663 W |

## esp-socket: ESP32: a page that works the circuit live

Left to itself for 100.0 ms, then watched for 2.000 s.

| The wire | Least | Mean | Most |
|---|---|---|---|
| LED1 anode | 98 nV | 99 nV | 99 nV |
| R1 B | 98 nV | 99 nV | 99 nV |
| R2 A | 3.276 V | 3.293 V | 3.295 V |
| R2 B | 2.463 V | 2.476 V | 2.478 V |
| RV1 wiper | 985.3 mV | 990.5 mV | 991.1 mV |
| The heat of its parts | 0.421 W | 0.545 W | 1.664 W |

## esp-servo: ESP32: a page that turns a servo

Left to itself for 100.0 ms, then watched for 2.000 s.

| The wire | Least | Mean | Most |
|---|---|---|---|
| BT1 + | 5.994 V | 5.994 V | 5.994 V |
| SV1 signal | 98 nV | 99 nV | 99 nV |
| The heat of its parts | 0.480 W | 0.604 W | 1.723 W |

## esp-mirror: ESP32: two boards on one Wi-Fi

Left to itself for 100.0 ms, then watched for 2.000 s.

| The wire | Least | Mean | Most |
|---|---|---|---|
| LED1 anode | 98 nV | 99 nV | 99 nV |
| LED2 anode | 98 nV | 99 nV | 99 nV |
| R1 A | 98 nV | 99 nV | 99 nV |
| R2 A | 98 nV | 99 nV | 99 nV |
| The heat of its parts | 0.839 W | 1.088 W | 3.326 W |

## esp-now: ESP32: two boards, no network

Left to itself for 100.0 ms, then watched for 2.000 s.

| The wire | Least | Mean | Most |
|---|---|---|---|
| LED1 anode | 0.000 V | 0.178 V | 1.777 V |
| LED2 anode | 0.000 V | 0.192 V | 1.920 V |
| R1 A | 0.000 V | 0.311 V | 3.113 V |
| R2 A | 0.000 V | 0.313 V | 3.130 V |
| The heat of its parts | 0.839 W | 1.094 W | 3.326 W |

## esp-time: ESP32: the hour from the network

Left to itself for 100.0 ms, then watched for 2.000 s.

| The wire | Least | Mean | Most |
|---|---|---|---|
| The heat of its parts | 0.440 W | 0.564 W | 1.688 W |

## esp-oled: ESP32: a clock on a display

Left to itself for 100.0 ms, then watched for 2.000 s.

| The wire | Least | Mean | Most |
|---|---|---|---|
| DS1 SCL | 3.275 V | 3.293 V | 3.295 V |
| DS1 SDA | 3.275 V | 3.293 V | 3.295 V |
| DS1 VCC | 3.275 V | 3.293 V | 3.295 V |
| The heat of its parts | 0.469 W | 0.609 W | 1.712 W |

## esp-mqtt: ESP32: two boards and a broker

Left to itself for 100.0 ms, then watched for 2.000 s.

| The wire | Least | Mean | Most |
|---|---|---|---|
| LED1 anode | 98 nV | 99 nV | 99 nV |
| LED2 anode | 98 nV | 99 nV | 99 nV |
| R1 A | 98 nV | 99 nV | 99 nV |
| R2 A | 98 nV | 99 nV | 99 nV |
| SW1 B | 3.276 V | 3.293 V | 3.295 V |
| The heat of its parts | 0.839 W | 1.088 W | 3.326 W |

## esp-motion: ESP32: a motion sensor

Left to itself for 100.0 ms, then watched for 2.000 s.

| The wire | Least | Mean | Most |
|---|---|---|---|
| LED1 anode | 99 nV | 99 nV | 99 nV |
| R1 A | 99 nV | 99 nV | 99 nV |
| U1 3V3 | 3.299 V | 3.299 V | 3.299 V |
| U1 IO6 | 3.069 V | 3.069 V | 3.069 V |
| U1 IO7 | 3.069 V | 3.069 V | 3.069 V |
| The heat of its parts | 133.5 mW | 133.5 mW | 133.5 mW |

## esp-sine: ESP32: a sine wave made of pulses

Left to itself for 100.0 ms, then watched for 2.000 s.

| The wire | Least | Mean | Most |
|---|---|---|---|
| C1 + | 0.163 V | 1.644 V | 3.129 V |
| R1 B | 0.005 V | 0.592 V | 3.294 V |
| The heat of its parts | 115.2 mW | 117.4 mW | 124.0 mW |

## led: LED with a series resistor

Left to itself for 50.00 ms, then watched for 1.000 s.

| The wire | Least | Mean | Most |
|---|---|---|---|
| BT1 + | 8.977 V | 8.977 V | 8.977 V |
| LED1 anode | 1.862 V | 1.862 V | 1.862 V |
| R1 A | 8.977 V | 8.977 V | 8.977 V |
| The heat of its parts | 136.2 mW | 136.2 mW | 136.2 mW |

## divider: Voltage divider with a potentiometer

Left to itself for 50.00 ms, then watched for 1.000 s.

| The wire | Least | Mean | Most |
|---|---|---|---|
| BT1 + | 8.999 V | 8.999 V | 8.999 V |
| RV1 wiper | 5.848 V | 5.848 V | 5.848 V |
| The heat of its parts | 8.102 mW | 8.102 mW | 8.102 mW |

## blink: Blink: a first program

Left to itself for 100.0 ms, then watched for 2.000 s.

| The wire | Least | Mean | Most |
|---|---|---|---|
| A1 D13 | 0.000 V | 2.336 V | 4.673 V |
| LED1 anode | 0.000 V | 0.922 V | 1.844 V |
| The heat of its parts | 75.0 mW | 107.1 mW | 139.2 mW |

## blinker: Two-transistor blinker

Left to itself for 100.0 ms, then watched for 2.000 s.

| The wire | Least | Mean | Most |
|---|---|---|---|
| BT1 + | 8.958 V | 8.977 V | 8.978 V |
| C1 + | 0.030 V | 3.217 V | 7.543 V |
| C1 - | -6.753 V | -1.180 V | 0.759 V |
| C2 + | 0.031 V | 4.164 V | 7.344 V |
| C2 - | -6.530 V | -0.697 V | 0.761 V |
| LED1 cathode | 7.096 V | 7.275 V | 7.544 V |
| LED2 cathode | 6.902 V | 7.132 V | 7.345 V |
| The heat of its parts | 133.2 mW | 138.4 mW | 252.4 mW |

## rc: RC low-pass filter

Left to itself for 10.00 ms, then watched for 200.0 ms.

| The wire | Least | Mean | Most |
|---|---|---|---|
| C1 + | -999.6 mV | 0.0 mV | 999.6 mV |
| R1 A | -32.25 mV | 0.00 mV | 32.25 mV |
| The heat of its parts | 644.7 µW | 644.7 µW | 644.7 µW |

## rectifier: Rectifier and smoothing capacitor

Left to itself for 100.0 ms, then watched for 2.000 s.

| The wire | Least | Mean | Most |
|---|---|---|---|
| C1 + | 3.20 µV | 31.54 µV | 59.64 µV |
| D1 anode | -9.511 V | -0.006 V | 9.493 V |
| D1 cathode | 0.000 V | 2.814 V | 8.836 V |
| The heat of its parts | 0.00 mW | 22.96 mW | 84.04 mW |

## opamp: Inverting amplifier

Left to itself for 10.00 ms, then watched for 200.0 ms.

| The wire | Least | Mean | Most |
|---|---|---|---|
| BT1 + | 12.00 V | 12.00 V | 12.00 V |
| BT2 - | -12.00 V | -12.00 V | -12.00 V |
| R1 A | -230.4 µV | 0.0 µV | 230.4 µV |
| R1 B | -4.838 mV | 0.000 mV | 4.838 mV |
| R2 B | -50.94 mV | 0.00 mV | 50.94 mV |
| The heat of its parts | 40.92 mW | 40.92 mW | 40.92 mW |

## rlc: RLC ringing

Left to itself for 25.00 ms, then watched for 500.0 ms.

| The wire | Least | Mean | Most |
|---|---|---|---|
| C1 + | 0.000 V | 2.497 V | 5.000 V |
| L1 A | 0.000 V | 2.500 V | 5.000 V |
| R1 A | 0.000 V | 2.500 V | 5.000 V |
| The heat of its parts | 0.000 µW | 0.895 µW | 1.833 µW |

## radio: AM radio receiver

Left to itself for 10.00 ms, then watched for 10.00 ms.

| The wire | Least | Mean | Most |
|---|---|---|---|
| C1 A | -148.6 mV | -83.1 mV | -28.9 mV |
| C2 + | 0.279 V | 0.751 V | 1.226 V |
| R1 A | -315.4 µV | -176.5 µV | -61.4 µV |
| VG1 + | -157.7 µV | -88.2 µV | -30.7 µV |
| The heat of its parts | 2.34 µW | 14.93 µW | 31.97 µW |

## heat: Heat and failure

Left to itself for 50.00 ms, then watched for 1.000 s.

| The wire | Least | Mean | Most |
|---|---|---|---|
| BT1 + | 8.911 V | 8.911 V | 8.911 V |
| LED1 anode | 1.988 V | 1.988 V | 1.988 V |
| R1 A | 8.910 V | 8.910 V | 8.910 V |
| The heat of its parts | 534.6 mW | 534.6 mW | 534.6 mW |

## night: Night light

Left to itself for 50.00 ms, then watched for 1.000 s.

| The wire | Least | Mean | Most |
|---|---|---|---|
| BT1 + | 9.000 V | 9.000 V | 9.000 V |
| LDR1 A | 245.3 mV | 245.3 mV | 245.3 mV |
| LED1 anode | 9.000 V | 9.000 V | 9.000 V |
| LED1 cathode | 7.284 V | 7.284 V | 7.284 V |
| The heat of its parts | 2.388 mW | 2.388 mW | 2.388 mW |

## thermo: Thermometer

Left to itself for 50.00 ms, then watched for 1.000 s.

| The wire | Least | Mean | Most |
|---|---|---|---|
| BT1 + | 5.000 V | 5.000 V | 5.000 V |
| R1 B | 2.499 V | 2.499 V | 2.499 V |
| The heat of its parts | 1.251 mW | 1.251 mW | 1.251 mW |

## button: A button and a light

Left to itself for 100.0 ms, then watched for 2.000 s.

| The wire | Least | Mean | Most |
|---|---|---|---|
| A1 D13 | 125 nV | 125 nV | 125 nV |
| A1 D2 | 4.997 V | 4.997 V | 4.997 V |
| LED1 anode | 125 nV | 125 nV | 125 nV |
| The heat of its parts | 74.96 mW | 74.96 mW | 74.96 mW |

## knob: A knob and a light

Left to itself for 50.00 ms, then watched for 1.000 s.

| The wire | Least | Mean | Most |
|---|---|---|---|
| A1 5V | 4.995 V | 4.996 V | 4.997 V |
| A1 A0 | 1.499 V | 1.499 V | 1.499 V |
| A1 D9 | 0.000 V | 1.400 V | 4.787 V |
| LED1 anode | 0.000 V | 0.865 V | 2.956 V |
| The heat of its parts | 77.5 mW | 89.6 mW | 119.0 mW |

## dusk: Night light, as a program

Left to itself for 50.00 ms, then watched for 1.000 s.

| The wire | Least | Mean | Most |
|---|---|---|---|
| A1 5V | 4.997 V | 4.997 V | 4.997 V |
| A1 A0 | 423.0 mV | 423.0 mV | 423.0 mV |
| A1 D9 | 125 nV | 125 nV | 125 nV |
| LED1 anode | 125 nV | 125 nV | 125 nV |
| The heat of its parts | 77.24 mW | 77.24 mW | 77.24 mW |

## display: A display

Left to itself for 50.00 ms, then watched for 1.000 s.

| The wire | Least | Mean | Most |
|---|---|---|---|
| A1 5V | 4.994 V | 4.994 V | 4.994 V |
| A1 A4 | 4.994 V | 4.994 V | 4.994 V |
| A1 A5 | 4.994 V | 4.994 V | 4.994 V |
| The heat of its parts | 150.6 mW | 150.6 mW | 150.6 mW |

## voltmeter: A voltmeter of your own

Left to itself for 50.00 ms, then watched for 1.000 s.

| The wire | Least | Mean | Most |
|---|---|---|---|
| A1 5V | 4.994 V | 4.994 V | 4.994 V |
| A1 A0 | 2.297 V | 2.297 V | 2.297 V |
| A1 A4 | 4.994 V | 4.994 V | 4.994 V |
| A1 A5 | 4.994 V | 4.994 V | 4.994 V |
| The heat of its parts | 153.1 mW | 153.1 mW | 153.1 mW |

## ir: Infrared obstacle sensor

Left to itself for 50.00 ms, then watched for 1.000 s.

| The wire | Least | Mean | Most |
|---|---|---|---|
| BT1 + | 4.998 V | 4.998 V | 4.998 V |
| IR1 anode | 1.180 V | 1.180 V | 1.180 V |
| IR1 collector | 4.996 V | 4.996 V | 4.996 V |
| LED1 anode | 4.998 V | 4.998 V | 4.998 V |
| LED1 cathode | 3.499 V | 3.499 V | 3.499 V |
| RV1 wiper | 2.500 V | 2.500 V | 2.500 V |
| The heat of its parts | 92.73 mW | 92.73 mW | 92.73 mW |

## counter: Obstacle counter

Left to itself for 50.00 ms, then watched for 1.000 s.

| The wire | Least | Mean | Most |
|---|---|---|---|
| A1 5V | 4.991 V | 4.991 V | 4.991 V |
| A1 A4 | 4.990 V | 4.990 V | 4.990 V |
| A1 A5 | 4.990 V | 4.990 V | 4.990 V |
| A1 D2 | 4.990 V | 4.990 V | 4.990 V |
| IR1 anode | 1.180 V | 1.180 V | 1.180 V |
| The heat of its parts | 237.1 mW | 237.1 mW | 237.1 mW |

## tiny: Program an ATtiny85

Left to itself for 100.0 ms, then watched for 2.000 s.

| The wire | Least | Mean | Most |
|---|---|---|---|
| A1 5V | 4.996 V | 4.996 V | 4.996 V |
| A1 D10 | 4.993 V | 4.994 V | 4.994 V |
| A1 D11 | 768.6 mV | 768.6 mV | 768.6 mV |
| A1 D12 | 768.6 mV | 768.6 mV | 768.6 mV |
| A1 D13 | 768.6 mV | 768.6 mV | 768.6 mV |
| A1 RST | 3.246 V | 4.901 V | 4.991 V |
| LED1 anode | 1.370 V | 1.370 V | 1.370 V |
| R1 B | 1.370 V | 1.370 V | 1.370 V |
| The heat of its parts | 99.9 mW | 99.9 mW | 100.2 mW |

## pic: Program a PIC16F877A

Left to itself for 100.0 ms, then watched for 2.000 s.

| The wire | Least | Mean | Most |
|---|---|---|---|
| BT1 + | 4.998 V | 4.998 V | 4.998 V |
| C1 - | 0 nV | 0 nV | 0 nV |
| C2 - | 0 nV | 0 nV | 0 nV |
| LED1 anode | 1.176 V | 1.176 V | 1.176 V |
| LED2 anode | 1.321 V | 1.321 V | 1.321 V |
| LED3 anode | 1.321 V | 1.321 V | 1.321 V |
| LED4 anode | 1.370 V | 1.370 V | 1.370 V |
| PG1 PGC | 0 nV | 0 nV | 0 nV |
| PG1 PGD | 0 nV | 0 nV | 0 nV |
| PG1 PGM | 0 nV | 0 nV | 0 nV |
| PG1 VDD | 0 nV | 0 nV | 0 nV |
| PG1 VPP | 0 nV | 0 nV | 0 nV |
| R1 A | 4.998 V | 4.998 V | 4.998 V |
| R2 A | 1.176 V | 1.176 V | 1.176 V |
| R3 A | 1.321 V | 1.321 V | 1.321 V |
| R4 A | 1.321 V | 1.321 V | 1.321 V |
| R5 A | 1.370 V | 1.370 V | 1.370 V |
| The heat of its parts | 24.99 mW | 24.99 mW | 24.99 mW |

## pic84: Program a PIC16F84A

Left to itself for 100.0 ms, then watched for 2.000 s.

| The wire | Least | Mean | Most |
|---|---|---|---|
| BT1 + | 4.998 V | 4.998 V | 4.998 V |
| C1 + | 0 nV | 0 nV | 0 nV |
| C2 + | 0 nV | 0 nV | 0 nV |
| LED1 anode | 1.370 V | 1.370 V | 1.370 V |
| LED2 anode | 1.370 V | 1.370 V | 1.370 V |
| LED3 anode | 1.321 V | 1.321 V | 1.321 V |
| LED4 anode | 1.176 V | 1.176 V | 1.176 V |
| PG1 PGC | 0 nV | 0 nV | 0 nV |
| PG1 PGD | 0 nV | 0 nV | 0 nV |
| PG1 PGM | 0 nV | 0 nV | 0 nV |
| PG1 VDD | 0 nV | 0 nV | 0 nV |
| PG1 VPP | 0 nV | 0 nV | 0 nV |
| R1 B | 4.998 V | 4.998 V | 4.998 V |
| R2 B | 1.370 V | 1.370 V | 1.370 V |
| R3 B | 1.370 V | 1.370 V | 1.370 V |
| R4 B | 1.321 V | 1.321 V | 1.321 V |
| R5 B | 1.176 V | 1.176 V | 1.176 V |
| The heat of its parts | 24.99 mW | 24.99 mW | 24.99 mW |

## icsp: Program a PIC where it sits

Left to itself for 100.0 ms, then watched for 2.000 s.

| The wire | Least | Mean | Most |
|---|---|---|---|
| C1 - | 0 nV | 0 nV | 0 nV |
| C2 - | 0 nV | 0 nV | 0 nV |
| LED1 anode | 0 nV | 0 nV | 0 nV |
| LED2 anode | 0 nV | 0 nV | 0 nV |
| LED3 anode | 0 nV | 0 nV | 0 nV |
| LED4 anode | 0 nV | 0 nV | 0 nV |
| PG1 PGC | 0 nV | 0 nV | 0 nV |
| PG1 PGD | 0 nV | 0 nV | 0 nV |
| PG1 VDD | 0 nV | 0 nV | 0 nV |
| PG1 VPP | 0 nV | 0 nV | 0 nV |
| R2 A | 0 nV | 0 nV | 0 nV |
| R3 A | 0 nV | 0 nV | 0 nV |
| R4 A | 0 nV | 0 nV | 0 nV |
| R5 A | 0 nV | 0 nV | 0 nV |
| The heat of its parts | 0 nW | 0 nW | 0 nW |

## tone: A tone from two transistors

Left to itself for 25.00 ms, then watched for 500.0 ms.

| The wire | Least | Mean | Most |
|---|---|---|---|
| BT1 + | 8.924 V | 8.958 V | 8.975 V |
| BZ1 - | 7.500 V | 8.174 V | 8.975 V |
| C1 + | 0.024 V | 3.705 V | 7.443 V |
| C1 - | -6.648 V | -0.816 V | 0.773 V |
| C2 + | -8.170 V | -1.375 V | 0.779 V |
| C2 - | 0.038 V | 4.067 V | 8.975 V |
| LED1 cathode | 7.064 V | 7.241 V | 7.448 V |
| The heat of its parts | 149.3 mW | 254.0 mW | 476.3 mW |

## bell: A buzzer and a button

Left to itself for 50.00 ms, then watched for 1.000 s.

| The wire | Least | Mean | Most |
|---|---|---|---|
| BT1 + | 5.000 V | 5.000 V | 5.000 V |
| BZ1 + | 1000 nV | 1000 nV | 1000 nV |
| The heat of its parts | 25 nW | 25 nW | 25 nW |

## regulator: A steady 5 V

Left to itself for 100.0 ms, then watched for 2.000 s.

| The wire | Least | Mean | Most |
|---|---|---|---|
| BT1 + | 12.00 V | 12.00 V | 12.00 V |
| C2 + | 5.002 V | 5.002 V | 5.002 V |
| LED1 anode | 2.048 V | 2.048 V | 2.048 V |
| R2 A | 50 nV | 50 nV | 50 nV |
| The heat of its parts | 221.1 mW | 221.1 mW | 221.1 mW |

## supply: A supply from the wall

Left to itself for 100.0 ms, then watched for 2.000 s.

| The wire | Least | Mean | Most |
|---|---|---|---|
| BR1 + | 16.05 V | 16.36 V | 16.80 V |
| BR1 ~ 1 | -0.84 V | 6.64 V | 17.50 V |
| BR1 ~ 2 | -0.83 V | 6.65 V | 17.57 V |
| C2 + | 12.00 V | 12.00 V | 12.00 V |
| F1 A | -295.8 V | 0.0 V | 295.8 V |
| F1 B | -295.8 V | 0.0 V | 295.8 V |
| The heat of its parts | 2.049 W | 2.386 W | 3.329 W |

## timer: A 555 that blinks

Left to itself for 100.0 ms, then watched for 2.000 s.

| The wire | Least | Mean | Most |
|---|---|---|---|
| BT1 + | 8.990 V | 8.991 V | 8.992 V |
| C1 + | 1.141 V | 4.364 V | 5.981 V |
| C2 + | 5.994 V | 5.994 V | 5.994 V |
| LED1 anode | 0.050 V | 1.206 V | 1.836 V |
| R1 B | 0.011 V | 5.433 V | 8.606 V |
| R3 A | 0.050 V | 4.855 V | 7.471 V |
| The heat of its parts | 58.6 mW | 112.4 mW | 142.2 mW |

## relay: A relay and its diode

Left to itself for 100.0 ms, then watched for 2.000 s.

| The wire | Least | Mean | Most |
|---|---|---|---|
| BT1 + | 5.000 V | 5.000 V | 5.000 V |
| BT2 + | 12.00 V | 12.00 V | 12.00 V |
| D1 anode | 5.000 V | 5.000 V | 5.000 V |
| K1 NO | 12.00 V | 12.00 V | 12.00 V |
| Q1 base | 465.0 mV | 465.0 mV | 465.0 mV |
| R1 A | 465.0 mV | 465.0 mV | 465.0 mV |
| The heat of its parts | 4.575 µW | 4.575 µW | 4.575 µW |

## threshold: A comparator decides

Left to itself for 50.00 ms, then watched for 1.000 s.

| The wire | Least | Mean | Most |
|---|---|---|---|
| BT1 + | 5.000 V | 5.000 V | 5.000 V |
| LDR1 B | 4.577 V | 4.577 V | 4.577 V |
| LED1 anode | 5.000 V | 5.000 V | 5.000 V |
| LED1 cathode | 3.905 V | 3.906 V | 3.906 V |
| RV1 wiper | 2.500 V | 2.500 V | 2.500 V |
| The heat of its parts | 6.022 mW | 6.022 mW | 6.022 mW |

## dimmer: A lamp dimmer

Left to itself for 100.0 ms, then watched for 2.000 s.

| The wire | Least | Mean | Most |
|---|---|---|---|
| C1 + | -26.36 V | 0.00 V | 26.37 V |
| D1 B | -396.1 mV | -0.2 mV | 396.3 mV |
| LA1 A | -295.8 V | 0.0 V | 295.8 V |
| LA1 B | -293.6 V | 0.0 V | 293.7 V |
| R1 B | -283.9 V | 0.0 V | 284.0 V |
| The heat of its parts | 0.00 W | 22.78 W | 88.86 W |

## motor: A motor and its speed

Left to itself for 50.00 ms, then watched for 1.000 s.

| The wire | Least | Mean | Most |
|---|---|---|---|
| BT1 + | 5.077 V | 5.777 V | 6.000 V |
| D1 anode | 0.006 V | 0.915 V | 3.426 V |
| Q1 gate | 0.000 V | 2.463 V | 4.926 V |
| R1 A | 0.000 V | 2.488 V | 4.975 V |
| The heat of its parts | 0.079 W | 0.465 W | 2.171 W |

## bridge: A bridge, by hand

Left to itself for 100.0 ms, then watched for 2.000 s.

| The wire | Least | Mean | Most |
|---|---|---|---|
| BT1 + | 7.374 V | 7.380 V | 7.380 V |
| M1 + | 6.556 V | 6.607 V | 6.608 V |
| M1 - | 748.6 mV | 749.4 mV | 785.9 mV |
| R1 A | 4.997 V | 4.997 V | 4.997 V |
| R2 A | 98.04 mV | 98.04 mV | 98.04 mV |
| SW1 A | 4.997 V | 4.997 V | 4.997 V |
| The heat of its parts | 0.955 W | 0.958 W | 1.119 W |

## robot: Two motors and a board

Left to itself for 3.100 s, then watched for 2.000 s.

| The wire | Least | Mean | Most |
|---|---|---|---|
| A1 D3 | 0.012 V | 2.193 V | 4.997 V |
| A1 D4 | 0.000 V | 3.498 V | 4.997 V |
| A1 D5 | 250.0 µV | 250.0 µV | 250.0 µV |
| A1 D7 | 250.0 µV | 250.0 µV | 250.0 µV |
| A1 D8 | 0.000 V | 3.498 V | 4.997 V |
| A1 D9 | 0.012 V | 2.206 V | 4.997 V |
| BT1 + | 7.303 V | 7.375 V | 7.396 V |
| M1 + | 2.557 V | 5.636 V | 6.724 V |
| M1 - | 0.657 V | 1.723 V | 4.840 V |
| M2 + | -0.561 V | 5.628 V | 6.725 V |
| M2 - | 0.657 V | 1.731 V | 7.957 V |
| The heat of its parts | 0.364 W | 1.304 W | 4.231 W |

## servo: A knob and a servo

Left to itself for 100.0 ms, then watched for 2.000 s.

| The wire | Least | Mean | Most |
|---|---|---|---|
| A1 5V | 4.997 V | 4.997 V | 4.997 V |
| A1 A0 | 2.498 V | 2.498 V | 2.498 V |
| A1 D9 | 0.000 V | 0.774 V | 4.996 V |
| BT1 + | 5.994 V | 5.994 V | 5.994 V |
| The heat of its parts | 137.4 mW | 137.4 mW | 137.6 mW |

## relay-board: A board and a relay

Left to itself for 100.0 ms, then watched for 2.000 s.

| The wire | Least | Mean | Most |
|---|---|---|---|
| A1 5V | 4.997 V | 4.997 V | 4.997 V |
| A1 D13 | 125 nV | 125 nV | 125 nV |
| A1 D2 | 4.997 V | 4.997 V | 4.997 V |
| BT1 + | 6.000 V | 6.000 V | 6.000 V |
| K1 NO | 6.000 V | 6.000 V | 6.000 V |
| The heat of its parts | 74.96 mW | 74.96 mW | 74.96 mW |

## fet-board: A MOSFET and a lamp

Left to itself for 50.00 ms, then watched for 1.000 s.

| The wire | Least | Mean | Most |
|---|---|---|---|
| A1 5V | 4.995 V | 4.996 V | 4.997 V |
| A1 A0 | 2.997 V | 2.998 V | 2.998 V |
| A1 D9 | 0.000 V | 2.867 V | 4.799 V |
| BT1 + | 11.81 V | 11.94 V | 12.00 V |
| LA1 A | 11.80 V | 11.94 V | 12.00 V |
| LA1 B | 0.56 V | 5.25 V | 12.00 V |
| The heat of its parts | 0.08 W | 3.62 W | 11.49 W |

## stepper: A stepper, step by step

Left to itself for 100.0 ms, then watched for 2.000 s.

| The wire | Least | Mean | Most |
|---|---|---|---|
| A1 D10 | 0.000 V | 2.481 V | 4.963 V |
| A1 D11 | 0.000 V | 2.457 V | 4.963 V |
| A1 D8 | 0.000 V | 2.481 V | 4.963 V |
| A1 D9 | 0.000 V | 2.506 V | 4.963 V |
| BT1 + | 4.959 V | 4.965 V | 4.979 V |
| M1 A | 0.680 V | 3.037 V | 6.116 V |
| M1 B | 0.674 V | 3.020 V | 6.114 V |
| M1 C | 0.671 V | 3.043 V | 6.115 V |
| M1 D | 0.676 V | 3.062 V | 6.117 V |
| M1 RED | 4.957 V | 4.963 V | 4.978 V |
| The heat of its parts | 702.2 mW | 792.1 mW | 905.8 mW |

## brownout: A board that starts again

Left to itself for 100.0 ms, then watched for 2.000 s.

| The wire | Least | Mean | Most |
|---|---|---|---|
| A1 5V | 2.253 V | 4.614 V | 5.000 V |
| A1 D9 | 0.1 µV | 281.8 µV | 499.5 µV |
| A1 VIN | 7.793 V | 8.783 V | 8.958 V |
| BT2 + | 6.000 V | 6.000 V | 6.000 V |
| C1 + | 1.914 V | 4.402 V | 4.812 V |
| The heat of its parts | 0.252 W | 1.355 W | 9.807 W |

## esp-coin: ESP32: a radio on a coin cell

Left to itself for 100.0 ms, then watched for 2.000 s.

| The wire | Least | Mean | Most |
|---|---|---|---|
| BT1 + | 1.190 V | 2.938 V | 2.973 V |
| The heat of its parts | 5.4 mW | 11.7 mW | 362.2 mW |

## brushless: A propeller and its throttle

Left to itself for 100.0 ms, then watched for 2.000 s.

| The wire | Least | Mean | Most |
|---|---|---|---|
| A1 5V | 5.002 V | 5.002 V | 5.002 V |
| A1 A0 | 1.751 V | 1.751 V | 1.751 V |
| A1 D9 | 0.000 V | 1.112 V | 4.999 V |
| BT1 + | 11.10 V | 11.10 V | 11.10 V |
| M1 A | 0 nV | 0 nV | 0 nV |
| M1 B | 0 nV | 0 nV | 0 nV |
| M1 C | 0 nV | 0 nV | 0 nV |
| The heat of its parts | 494.1 mW | 494.4 mW | 495.3 mW |

## nrf-link: A knob here, a light there

Left to itself for 50.00 ms, then watched for 1.000 s.

| The wire | Least | Mean | Most |
|---|---|---|---|
| A1 5V | 4.993 V | 4.994 V | 4.996 V |
| A1 A0 | 1.748 V | 1.748 V | 1.749 V |
| A1 D3 | 0.000 V | 4.496 V | 4.783 V |
| A2 5V | 4.992 V | 4.993 V | 4.996 V |
| A2 D3 | 0.000 V | 1.530 V | 4.781 V |
| C1 + | 3.299 V | 3.300 V | 3.300 V |
| C2 + | 3.299 V | 3.299 V | 3.300 V |
| LED1 anode | 0.000 V | 1.883 V | 2.003 V |
| LED2 anode | 0.000 V | 0.641 V | 2.003 V |
| the wire CE1 | 0.000 V | 4.744 V | 4.996 V |
| the wire CE2 | 0.000 V | 4.743 V | 4.993 V |
| the wire CSN1 | 4.993 V | 4.994 V | 4.996 V |
| the wire CSN2 | 0.000 V | 4.980 V | 4.996 V |
| the wire MISO1 | 44.98 mV | 44.99 mV | 45.01 mV |
| the wire MISO2 | 44.97 mV | 44.98 mV | 45.01 mV |
| the wire MOSI1 | 125 nV | 125 nV | 125 nV |
| the wire MOSI2 | 125 nV | 125 nV | 125 nV |
| the wire SCK1 | 125 nV | 125 nV | 125 nV |
| the wire SCK2 | 125 nV | 125 nV | 125 nV |
| The heat of its parts | 202.4 mW | 319.5 mW | 353.6 mW |

## lora-link: A reading from far away

Left to itself for 100.0 ms, then watched for 2.000 s.

| The wire | Least | Mean | Most |
|---|---|---|---|
| RV1 wiper | 164.7 mV | 164.9 mV | 164.9 mV |
| RV2 wiper | 164.9 mV | 164.9 mV | 164.9 mV |
| the wire 3V3_1 | 3.294 V | 3.299 V | 3.299 V |
| the wire 3V3_2 | 3.298 V | 3.298 V | 3.298 V |
| the wire DIO1 | 329 nV | 330 nV | 330 nV |
| the wire DIO2 | 330 nV | 330 nV | 330 nV |
| the wire MISO1 | 29.67 mV | 29.72 mV | 29.72 mV |
| the wire MISO2 | 29.71 mV | 29.71 mV | 29.71 mV |
| the wire MOSI1 | 29.67 mV | 29.72 mV | 29.72 mV |
| the wire MOSI2 | 29.71 mV | 29.71 mV | 29.71 mV |
| the wire NSS1 | 0.000 V | 3.241 V | 3.299 V |
| the wire NSS2 | 3.298 V | 3.298 V | 3.298 V |
| the wire RST1 | 3.294 V | 3.299 V | 3.299 V |
| the wire RST2 | 3.298 V | 3.298 V | 3.298 V |
| the wire SCK1 | 29.67 mV | 29.72 mV | 29.72 mV |
| the wire SCK2 | 29.71 mV | 29.71 mV | 29.71 mV |
| The heat of its parts | 299.1 mW | 307.6 mW | 725.2 mW |

## fuse: A fuse that gives way

Left to itself for 50.00 ms, then watched for 1.000 s.

| The wire | Least | Mean | Most |
|---|---|---|---|
| BT1 + | 11.95 V | 11.96 V | 11.96 V |
| F1 B | 11.90 V | 11.92 V | 11.92 V |
| LA2 A | 7 nV | 7 nV | 7 nV |
| The heat of its parts | 5.017 W | 5.054 W | 6.233 W |

## jfet: A JFET and its gate

Left to itself for 50.00 ms, then watched for 1.000 s.

| The wire | Least | Mean | Most |
|---|---|---|---|
| AM1 + | 8.995 V | 8.995 V | 8.995 V |
| AM1 - | 8.995 V | 8.995 V | 8.995 V |
| BT2 - | -3.000 V | -3.000 V | -3.000 V |
| Q1 drain | 5.821 V | 5.821 V | 5.821 V |
| Q1 gate | -150.0 µV | -150.0 µV | -150.0 µV |
| The heat of its parts | 29.47 mW | 29.47 mW | 29.47 mW |

## latch: A thyristor that stays on

Left to itself for 50.00 ms, then watched for 1.000 s.

| The wire | Least | Mean | Most |
|---|---|---|---|
| BT1 + | 12.00 V | 12.00 V | 12.00 V |
| LA1 A | 12.00 V | 12.00 V | 12.00 V |
| LA1 B | 12.00 V | 12.00 V | 12.00 V |
| Q1 gate | 363.0 mV | 363.0 mV | 363.0 mV |
| R1 A | 363.0 mV | 363.0 mV | 363.0 mV |
| The heat of its parts | 1.544 µW | 1.544 µW | 1.544 µW |

## touch: A touch switch

Left to itself for 50.00 ms, then watched for 1.000 s.

| The wire | Least | Mean | Most |
|---|---|---|---|
| BT1 + | 9.000 V | 9.000 V | 9.000 V |
| LED1 anode | 9.000 V | 9.000 V | 9.000 V |
| LED1 cathode | 7.878 V | 7.934 V | 7.989 V |
| Q1 base | 89.11 mV | 89.12 mV | 89.13 mV |
| Q1 emitter | 200.1 mV | 253.4 mV | 295.9 mV |
| R1 A | 98.01 mV | 98.02 mV | 98.03 mV |
| The heat of its parts | 80 nW | 82 nW | 86 nW |

## water: A water-level alarm

Left to itself for 50.00 ms, then watched for 1.000 s.

| The wire | Least | Mean | Most |
|---|---|---|---|
| BT1 + | 6.000 V | 6.000 V | 6.000 V |
| BZ1 - | 6.000 V | 6.000 V | 6.000 V |
| Q1 base | 600.5 µV | 600.5 µV | 600.5 µV |
| R1 A | 660.5 µV | 660.5 µV | 660.5 µV |
| The heat of its parts | 36 nW | 36 nW | 36 nW |

## rundown: A battery that runs down

Left to itself for 100.0 ms, then watched for 2.000 s.

| The wire | Least | Mean | Most |
|---|---|---|---|
| BT1 + | 8.533 V | 8.824 V | 9.405 V |
| LED1 anode | 1.901 V | 1.907 V | 1.920 V |
| R1 A | 8.533 V | 8.824 V | 9.405 V |
| The heat of its parts | 172.2 mW | 185.9 mW | 214.2 mW |

## battery-test: A battery tester

Left to itself for 50.00 ms, then watched for 1.000 s.

| The wire | Least | Mean | Most |
|---|---|---|---|
| BT1 + | 8.988 V | 8.988 V | 8.988 V |
| BT2 + | 1.480 V | 1.480 V | 1.480 V |
| LED1 anode | 1.988 V | 1.988 V | 1.988 V |
| R2 B | 1.198 V | 1.198 V | 1.198 V |
| The heat of its parts | 171.5 mW | 171.5 mW | 171.5 mW |

## continuity: A continuity tester

Left to itself for 50.00 ms, then watched for 1.000 s.

| The wire | Least | Mean | Most |
|---|---|---|---|
| BT1 + | 5.945 V | 5.945 V | 5.945 V |
| BZ1 - | 90.28 mV | 90.28 mV | 90.28 mV |
| Q1 base | 754.0 mV | 754.0 mV | 754.0 mV |
| R1 B | 11.87 mV | 11.87 mV | 11.87 mV |
| R2 B | 283.1 mV | 283.1 mV | 283.1 mV |
| The heat of its parts | 221.0 mW | 221.0 mW | 221.0 mW |

## fan: A fan that follows the heat

Left to itself for 50.00 ms, then watched for 1.000 s.

| The wire | Least | Mean | Most |
|---|---|---|---|
| BT1 + | 3.000 V | 3.000 V | 3.000 V |
| D1 anode | 3.000 V | 3.000 V | 3.000 V |
| Q1 gate | 31.78 mV | 31.78 mV | 31.78 mV |
| R1 A | 744.3 mV | 744.3 mV | 744.3 mV |
| RV1 wiper | 1.020 V | 1.020 V | 1.020 V |
| The heat of its parts | 3.386 mW | 3.386 mW | 3.386 mW |

## servo-tester: A servo tester

Left to itself for 100.0 ms, then watched for 2.000 s.

| The wire | Least | Mean | Most |
|---|---|---|---|
| BT1 + | 5.994 V | 5.994 V | 5.994 V |
| BT2 + | 5.997 V | 5.997 V | 5.997 V |
| C1 + | 2.005 V | 2.894 V | 3.992 V |
| C2 + | 3.996 V | 3.996 V | 3.996 V |
| D1 anode | 0.004 V | 0.281 V | 4.386 V |
| R1 A | 2.292 V | 2.464 V | 5.000 V |
| SV1 signal | 0.050 V | 0.402 V | 4.593 V |
| The heat of its parts | 82.76 mW | 84.31 mW | 87.97 mW |

## tone-decoder: A tone decoder

Left to itself for 50.00 ms, then watched for 1.000 s.

| The wire | Least | Mean | Most |
|---|---|---|---|
| BT1 + | 8.989 V | 8.989 V | 8.989 V |
| C1 + | -2.029 V | -0.001 V | 2.009 V |
| C2 + | 1.418 V | 1.478 V | 1.537 V |
| LED1 anode | 1.988 V | 1.988 V | 1.988 V |
| R1 A | -4.985 V | 0.000 V | 4.985 V |
| R3 B | 749.1 mV | 749.1 mV | 749.1 mV |
| The heat of its parts | 66.49 mW | 66.67 mW | 66.94 mW |

## clap: A clap switch

Left to itself for 50.00 ms, then watched for 1.000 s.

| The wire | Least | Mean | Most |
|---|---|---|---|
| BT1 + | 8.999 V | 8.999 V | 8.999 V |
| C1 + | 5.824 V | 5.824 V | 5.824 V |
| C1 - | 642.7 mV | 642.7 mV | 642.7 mV |
| LED1 anode | 8.999 V | 8.999 V | 8.999 V |
| LED1 cathode | 7.694 V | 7.694 V | 7.694 V |
| Q1 collector | 108.3 mV | 108.3 mV | 108.3 mV |
| Q2 gate | 89.32 mV | 89.32 mV | 89.32 mV |
| R6 A | 8.999 V | 8.999 V | 8.999 V |
| The heat of its parts | 6.570 mW | 6.570 mW | 6.570 mW |

## intercom: An intercom

Left to itself for 50.00 ms, then watched for 1.000 s.

| The wire | Least | Mean | Most |
|---|---|---|---|
| BT1 + | 4.454 V | 4.464 V | 4.483 V |
| BT2 - | -4.494 V | -4.494 V | -4.494 V |
| BZ1 + | 0.303 V | 0.816 V | 1.020 V |
| C1 + | 0.435 V | 2.462 V | 2.718 V |
| C1 - | 0.4 mV | 18.0 mV | 136.7 mV |
| C2 + | 1.749 V | 3.907 V | 4.167 V |
| R2 B | 0.369 mV | 1.050 mV | 1.691 mV |
| The heat of its parts | 69.8 mW | 125.2 mW | 153.1 mW |

## Figures that moved, and why

None has moved since the page was first written, in 0.1.20.
