# Bill of materials

Parts for one **Monitor**. See [CONTEXT.md](../CONTEXT.md) for the domain terms.

| # | Part | Qty | Role | Interface / power | Approx. price |
|---|------|-----|------|-------------------|---------------|
| 1 | **ESP32-C6-DevKitC-1 N8** (8 MB flash, onboard WS2812 on GPIO8 shows the **Status**) | 1 | MCU and Wi-Fi | 5 V USB-C in, 3.3 V logic | €8–12 |
| 2 | **Sensirion SCD41** breakout (Adafruit 5190, Seeed, M5 or similar) | 1 | CO₂ (photoacoustic), plus temperature and RH | I²C `0x62`, 3.3 V | €35–50 |
| 3 | **Sensirion SEN55** | 1 | PM1/2.5/4/10, VOC Index, NOx Index, plus temperature and RH | I²C `0x69`, **5 V supply**, 3.3 V-compatible I²C | €30–40 |
| 4 | SEN55 cable (JST GHR-06V, 1.25 mm pitch, 6-pin, to Dupont or bare wire) | 1 | Connects the SEN55 | — | €2–5 |
| 5 | **BMP280** breakout (3.3 V version) | 1 | Barometric pressure | I²C `0x76`/`0x77`, 3.3 V | €2–8 |
| 6 | 4.7 kΩ resistors | 2 | SDA/SCL pull-ups, only if the breakouts lack them | — | <€1 |
| 7 | Perfboard or small proto PCB, plus headers | 1 | Wiring | — | €2–5 |
| 8 | Jumper wire / JST-SH (Qwiic/STEMMA QT) cables | — | Wiring | — | €2–5 |
| 9 | USB-C cable plus 5 V ≥1 A power supply | 1 | Power | — | €5–10 |
| 10 | Ventilated enclosure (3D-printed or vented project box) | 1 | Housing | — | €0–10 |
| 11 | M2.5/M3 screws and standoffs | ~8 | Mounting | — | €1–3 |

**Rough total: €85–145** (target ≤ €120, DESIGN.md F11). Most of the cost is the two Sensirion sensors. Prices are ballpark; check your supplier.

## Wiring

One shared I²C bus on SDA = GPIO6, SCL = GPIO7: SCD41 at `0x62`, SEN55 at `0x69`, BMP280 at `0x76`. No address conflicts.

```
ESP32-C6-DevKitC-1      SCD41 (0x62)   BMP280 (0x76)   SEN55 (0x69), JST-GH 6-pin
------------------      ------------   -------------   --------------------------
5V  ─────────────────────────────────────────────────── 1 VDD
3V3 ──────────────────── VIN ───────── VIN
GND ──────────────────── GND ───────── GND ──────────── 2 GND, 5 SEL
GPIO6 (SDA) ──────────── SDA ───────── SDA ──────────── 3 SDA
GPIO7 (SCL) ──────────── SCL ───────── SCL ──────────── 4 SCL
                                       SDO → GND        6 NC
GPIO8: onboard WS2812 (Status), nothing to wire
```

- **Only the SEN55 VDD takes 5 V.** ESP32 GPIOs are not 5 V tolerant, and breakouts tie their pull-ups to VIN: feed the SCD41 and BMP280 from 3V3. The SEN55 I²C lines run at 3.3 V.
- **SEL to GND** selects I²C on the SEN55.
- **SDO to GND** puts the BMP280 at `0x76`; many modules default to `0x77`.
- **Pull-ups**: the SCD41 and BMP280 breakouts usually carry 10 kΩ each, about 5 kΩ in parallel, enough at 100 kHz. Unpowered, measure SDA→3V3 and SCL→3V3: 2–10 kΩ is fine; open circuit means fit the two 4.7 kΩ.
- **SEN55 cable colours vary by supplier.** Check pin 1 against the Sensirion datasheet before power-up: reversed supply kills the sensor.

## Breadboard bring-up

The DevKitC-1 covers almost a whole breadboard: use two side by side, or female-to-female jumpers. The firmware logs an I²C scan at every boot (`I2C scan: [...]`, then a warning for each missing chip); read it with `just fw::monitor`.

1. Power and GND only, no sensors: 5V and 3V3 measure right.
2. BMP280 and SCD41: the scan lists `0x62` and `0x76`.
3. SEN55: the scan adds `0x69`, the fan spins.
4. All three, Wi-Fi up: **Snapshots** arrive on `just sub`.

## Carrier PCB

The PCB carries the DevKit rather than an ESP32 module, so the board stays removable and flashes over USB.

- Female headers for the DevKitC-1.
- JST-GH 6-pin socket (SM06B-GHS-TB) for the SEN55, with 47–100 µF on its 5 V next to the socket: the fan draws current in bursts.
- JST-SH 4-pin (Qwiic/STEMMA QT) sockets for the SCD41 and BMP280, so they sit on a short cable away from the heat sources (see Enclosure).
- Footprints for the two 4.7 kΩ pull-ups, fitted only if bring-up step 2 shows none.

## Enclosure

- Give the SEN55's inlet and outlet a clear airflow path.
- Keep the SCD41 and BMP280 away from the ESP32 and the SEN55 fan exhaust. Their heat skews temperature and RH, which is why the temperature-offset **Calibration** exists.

## Optional

- E-paper screen (~2.9", SPI) to show **Readings** on the device (v2).
- External WS2812 LED when the board sits inside an enclosure.
- Push button to trigger the forced CO₂ **Calibration** at 420 ppm without sending a **Command**.
