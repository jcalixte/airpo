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

- **Shared I²C bus** on SDA = GPIO6, SCL = GPIO7: SCD41 at `0x62`, SEN55 at `0x69`, BMP280 at `0x76`. No address conflicts, so one SDA/SCL pair serves all three.
- **SEN55 power**: VDD must be 5 V, so take it from the board's 5V/VBUS pin, not 3V3. Its I²C lines work at 3.3 V. Tie SEL to GND to select I²C mode.

## Enclosure

- Give the SEN55's inlet and outlet a clear airflow path.
- Keep the SCD41 and BMP280 away from the ESP32 and the SEN55 fan exhaust. Their heat skews temperature and RH, which is why the temperature-offset **Calibration** exists.

## Optional

- E-paper screen (~2.9", SPI) to show **Readings** on the device (v2).
- External WS2812 LED when the board sits inside an enclosure.
- Push button to trigger the forced CO₂ **Calibration** at 420 ppm without sending a **Command**.
