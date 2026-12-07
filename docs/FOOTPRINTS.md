# What the parts of Kislap are on a board

Written by `tools/kicad_footprints.py` from the footprint libraries of KiCad 10.0: do not
change it by hand, run the tool again. It is the yardstick for the stage in which Kislap
lays its parts out on a printed circuit board (`docs/NEXT.md`, stage P): each part is to
have the pads, the pitch and the holes that are written here.

The data is KiCad's: © the KiCad Library Team and its contributors, under CC BY-SA 4.0
with the exception for designs (https://www.kicad.org/libraries/license/). A board that
is laid out with these footprints is its maker's own. This table, as a rewriting of the
library, stays under that licence.

Lengths are in millimetres. The pitch is the least distance between two pads. The span is
how far apart the outermost pads are, across and along. The room is the courtyard: the
outline that no other part may come inside.

| Part of Kislap | Footprint of KiCad | Pads | Pitch | Span of its pads | Holes | Room |
| --- | --- | --- | --- | --- | --- | --- |
| Resistor, 1/4 W, with leads | `Resistor_THT:R_Axial_DIN0207_L6.3mm_D2.5mm_P10.16mm_Horizontal` | 2 | 10.16 | 10.16 x 0 | 0.8 | 12.26 x 3 |
| Resistor, 1/2 W | `Resistor_THT:R_Axial_DIN0309_L9.0mm_D3.2mm_P12.70mm_Horizontal` | 2 | 12.7 | 12.7 x 0 | 0.8 | 14.8 x 3.7 |
| Resistor, 1 W | `Resistor_THT:R_Axial_DIN0411_L9.9mm_D3.6mm_P15.24mm_Horizontal` | 2 | 15.24 | 15.24 x 0 | 1.2 | 18.14 x 4.1 |
| Resistor, 2 W | `Resistor_THT:R_Axial_DIN0414_L11.9mm_D4.5mm_P20.32mm_Horizontal` | 2 | 20.32 | 20.32 x 0 | 1.2 | 23.22 x 5 |
| Resistor, 0603 | `Resistor_SMD:R_0603_1608Metric` | 2 | 1.65 | 1.65 x 0 | none | 2.96 x 1.46 |
| Resistor, 0805 | `Resistor_SMD:R_0805_2012Metric` | 2 | 1.82 | 1.82 x 0 | none | 3.36 x 1.9 |
| Resistor, 1206 | `Resistor_SMD:R_1206_3216Metric` | 2 | 2.92 | 2.92 x 0 | none | 4.56 x 2.26 |
| Potentiometer, 9 mm | `Potentiometer_THT:Potentiometer_Alps_RK09K_Single_Vertical` | 4 | 2.5 | 7 x 8.8 | 1, 2.1 | 14.4 x 13.3 |
| Trimmer, 3296W | `Potentiometer_THT:Potentiometer_Bourns_3296W_Vertical` | 3 | 2.54 | 5.08 x 0 | 0.8 | 10.04 x 5.33 |
| Capacitor, ceramic disc | `Capacitor_THT:C_Disc_D5.0mm_W2.5mm_P5.00mm` | 2 | 5 | 5 x 0 | 0.8 | 7.1 x 3 |
| Capacitor, small ceramic | `Capacitor_THT:C_Disc_D3.0mm_W1.6mm_P2.50mm` | 2 | 2.5 | 2.5 x 0 | 0.8 | 4.6 x 2.1 |
| Capacitor, 0805 | `Capacitor_SMD:C_0805_2012Metric` | 2 | 1.9 | 1.9 x 0 | none | 3.4 x 1.96 |
| Capacitor, film | `Capacitor_THT:C_Rect_L7.2mm_W2.5mm_P5.00mm_FKS2_FKP2_MKS2_MKP2` | 2 | 5 | 5 x 0 | 0.8 | 7.7 x 3 |
| Electrolytic, 5 mm | `Capacitor_THT:CP_Radial_D5.0mm_P2.00mm` | 2 | 2 | 2 x 0 | 0.8 | 5.5 x 5.5 |
| Electrolytic, 6.3 mm | `Capacitor_THT:CP_Radial_D6.3mm_P2.50mm` | 2 | 2.5 | 2.5 x 0 | 0.8 | 6.8 x 6.8 |
| Electrolytic, 8 mm | `Capacitor_THT:CP_Radial_D8.0mm_P3.50mm` | 2 | 3.5 | 3.5 x 0 | 0.8 | 8.5 x 8.5 |
| Electrolytic, 10 mm | `Capacitor_THT:CP_Radial_D10.0mm_P5.00mm` | 2 | 5 | 5 x 0 | 1 | 10.5 x 10.5 |
| Tantalum bead | `Capacitor_THT:CP_Radial_Tantal_D4.5mm_P2.50mm` | 2 | 2.5 | 2.5 x 0 | 0.8 | 5.06 x 5.06 |
| Inductor, drum | `Inductor_THT:L_Radial_D7.8mm_P5.00mm_Fastron_07HCP` | 2 | 5 | 5 x 0 | 1.3 | 8.7 x 8.7 |
| Inductor, axial | `Inductor_THT:L_Axial_L5.3mm_D2.2mm_P10.16mm_Horizontal_Vishay_IM-1` | 2 | 10.16 | 10.16 x 0 | 0.8 | 12.26 x 2.7 |
| Diode, DO-35 (1N4148) | `Diode_THT:D_DO-35_SOD27_P7.62mm_Horizontal` | 2 | 7.62 | 7.62 x 0 | 0.8 | 9.72 x 2.5 |
| Diode, DO-41 (1N400x) | `Diode_THT:D_DO-41_SOD81_P10.16mm_Horizontal` | 2 | 10.16 | 10.16 x 0 | 1.1 | 12.86 x 3.2 |
| Diode, DO-201 (1N540x) | `Diode_THT:D_DO-201AD_P15.24mm_Horizontal` | 2 | 15.24 | 15.24 x 0 | 1.6 | 18.94 x 5.7 |
| Diode, SOD-123 | `Diode_SMD:D_SOD-123` | 2 | 3.3 | 3.3 x 0 | none | 4.7 x 2.3 |
| Diode, SMA (SS14) | `Diode_SMD:D_SMA` | 2 | 4 | 4 x 0 | none | 7 x 3.5 |
| Bridge, round (W10M) | `Diode_THT:Diode_Bridge_Round_D9.8mm` | 4 | 5.08 | 5.08 x 5.08 | 1 | 9.35 x 10.31 |
| LED, 5 mm | `LED_THT:LED_D5.0mm` | 2 | 2.54 | 2.54 x 0 | 0.9 | 6.43 x 6.42 |
| LED, 3 mm | `LED_THT:LED_D3.0mm` | 2 | 2.54 | 2.54 x 0 | 0.9 | 4.84 x 4.42 |
| LED, 0805 | `LED_SMD:LED_0805_2012Metric` | 2 | 1.88 | 1.88 x 0 | none | 3.36 x 1.9 |
| Transistor, TO-92 | `Package_TO_SOT_THT:TO-92_Inline` | 3 | 1.27 | 2.54 x 0 | 0.75 | 5.46 x 4.74 |
| Transistor, TO-220 | `Package_TO_SOT_THT:TO-220-3_Vertical` | 3 | 2.54 | 5.08 x 0 | 1.1 | 10.5 x 4.9 |
| Transistor, TO-126 | `Package_TO_SOT_THT:TO-126-3_Vertical` | 3 | 2.28 | 4.56 x 0 | 1 | 8.5 x 3.75 |
| Transistor, SOT-23 | `Package_TO_SOT_SMD:SOT-23` | 3 | 1.9 | 1.88 x 1.9 | none | 3.86 x 3.4 |
| Regulator, SOT-223 (AMS1117) | `Package_TO_SOT_SMD:SOT-223-3_TabPin2` | 3 | 2.3 | 6.3 x 4.6 | none | 8.8 x 7.2 |
| Chip, DIP-4 (PC817) | `Package_DIP:DIP-4_W7.62mm` | 4 | 2.54 | 7.62 x 2.54 | 0.8 | 9.73 x 5.59 |
| Chip, DIP-8 (741, 555, LM393, ATtiny85) | `Package_DIP:DIP-8_W7.62mm` | 8 | 2.54 | 7.62 x 7.62 | 0.8 | 9.73 x 10.66 |
| Chip, DIP-14 | `Package_DIP:DIP-14_W7.62mm` | 14 | 2.54 | 7.62 x 15.24 | 0.8 | 9.73 x 18.3 |
| Chip, DIP-16 | `Package_DIP:DIP-16_W7.62mm` | 16 | 2.54 | 7.62 x 17.78 | 0.8 | 9.73 x 20.82 |
| Chip, DIP-18 (PIC16F84A) | `Package_DIP:DIP-18_W7.62mm` | 18 | 2.54 | 7.62 x 20.32 | 0.8 | 9.73 x 23.36 |
| Chip, DIP-28 (ATmega328P) | `Package_DIP:DIP-28_W7.62mm` | 28 | 2.54 | 7.62 x 33.02 | 0.8 | 9.73 x 36.08 |
| Chip, DIP-40 (PIC16F877A) | `Package_DIP:DIP-40_W15.24mm` | 40 | 2.54 | 15.24 x 48.26 | 0.8 | 17.34 x 51.31 |
| Chip, SOIC-8 | `Package_SO:SOIC-8_3.9x4.9mm_P1.27mm` | 8 | 1.27 | 4.95 x 3.81 | none | 7.4 x 5.4 |
| Crystal, HC-49 | `Crystal:Crystal_HC49-4H_Vertical` | 2 | 4.88 | 4.88 x 0 | 0.8 | 12.06 x 5.66 |
| Push button, 6 mm | `Button_Switch_THT:SW_PUSH_6mm` | 2 | 4.5 | 6.5 x 4.5 | 1.1 | 9.5 x 7.5 |
| Buzzer, 12 mm | `Buzzer_Beeper:Buzzer_12x9.5RM7.6` | 2 | 7.6 | 7.6 x 0 | 1 | 12.5 x 12.5 |
| Relay, SRD-05VDC-SL-C | `Relay_THT:Relay_SPDT_SANYOU_SRD_Series_Form_C` | 5 | 6.26 | 14.2 x 12.05 | 1, 1.3 | 20.1 x 15.9 |
| Fuse holder, 5 x 20 mm | `Fuse:Fuseholder_Cylinder-5x20mm_Stelvio-Kontek_PTF78_Horizontal_Open` | 2 | 22.6 | 22.6 x 0 | 1.5 | 26.3 x 9.9 |
| Arduino Nano | `Module:Arduino_Nano` | 30 | 2.54 | 15.24 x 35.56 | 1 | 18.28 x 46.22 |
| ESP32-WROOM-32, the module itself | `RF_Module:ESP32-WROOM-32` | 39 | 0.76 | 17.5 x 17.76 | 0.2 | 48 x 41.25 |
| ESP32-C3-WROOM-02, the module itself | `RF_Module:ESP32-C3-WROOM-02` | 19 | 0.55 | 17.5 x 12 | 0.2 | 28.5 x 25.5 |
| Arduino Uno R3 | `Module:Arduino_UNO_R3` | 32 | 2.54 | 44.7 x 48.26 | 1 | 75.43 x 53.84 |
| Raspberry Pi Pico | `Module:RaspberryPi_Pico_Common_THT` | 40 | 2.54 | 17.78 x 48.26 | 1 | 23.08 x 53.85 |
| ESP32-S3-WROOM-1, the module itself | `RF_Module:ESP32-S3-WROOM-1` | 41 | 0.7 | 17.5 x 17.76 | 0.2 | 48 x 41.2 |
| Header, 1 x 4, 2.54 mm (OLED, sensors) | `Connector_PinHeader_2.54mm:PinHeader_1x04_P2.54mm_Vertical` | 4 | 2.54 | 0 x 7.62 | 1 | 3.54 x 11.16 |
| Header, 1 x 8, 2.54 mm (GY-521) | `Connector_PinHeader_2.54mm:PinHeader_1x08_P2.54mm_Vertical` | 8 | 2.54 | 0 x 17.78 | 1 | 3.54 x 21.32 |
| Header, 1 x 15, 2.54 mm (a row of a board) | `Connector_PinHeader_2.54mm:PinHeader_1x15_P2.54mm_Vertical` | 15 | 2.54 | 0 x 35.56 | 1 | 3.54 x 39.12 |
| USB-C socket, 16 pins | `Connector_USB:USB_C_Receptacle_HRO_TYPE-C-31-M-12` | 17 | 0.5 | 8.64 x 5.09 | 0.6 | 10.64 x 9.42 |
| Screw terminal, 2 ways, 5 mm | `TerminalBlock:TerminalBlock_MaiXu_MX126-5.0-02P_1x02_P5.00mm` | 2 | 5 | 5 x 0 | 1.3 | 11.5 x 8.81 |
