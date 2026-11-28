# Airpo v1 — Design (QFD)

Design of Airpo v1: one **Monitor** (ESP32-C6 + SCD41 + SEN55 + BMP280) publishing **Snapshots** to a self-hosted MQTT broker, checked with `mosquitto_sub`. The backend, web app, Android app and **Alerts** are out of scope and come later. Relies on [CONTEXT.md](./CONTEXT.md), [ADR 0001](./docs/adr/0001-rust-std-on-esp-idf.md) and [ADR 0002](./docs/adr/0002-self-hosted-mqtt-json-snapshots.md).

Strength weights used in matrices: **9** strong, **3** medium, **1** weak, blank none.

---

## 1. Goals — the WHATs

| ID  | Goal                                                                                  | Weight | Source |
|-----|---------------------------------------------------------------------------------------|:------:|--------|
| G1  | Know at a glance when a room's air needs action (open a window, turn on the hood)     |   10   | The reason a **Monitor** exists |
| G2  | Trust the numbers: **Readings** close to a reference instrument                       |    8   | Sensor choice, **Calibration** |
| G3  | Keep every **Snapshot** at home: no third-party cloud, no subscription                |    8   | [ADR 0002](./docs/adr/0002-self-hosted-mqtt-json-snapshots.md) |
| G4  | A **Monitor** runs for weeks untouched and updates without being unplugged             |    7   | Mains power, OTA |
| G6  | Cost clearly less than a commercial monitor (AirLab: €239 for one, €219 each for three or more, 2026-11 Black Friday; €260 list price; power adapter sold separately) | 7 | AusAir product page, 2026-11-28 |
| G5  | Learn embedded Rust by building it; learning only part of it is fine                  |    6   | [ADR 0001](./docs/adr/0001-rust-std-on-esp-idf.md) |

## 2. Functions — the HOWs

| ID  | Function                                                                         | Dir | Target (v1)                        | Target (future)            |
|-----|----------------------------------------------------------------------------------|:---:|------------------------------------|----------------------------|
| **Signal** | | | | |
| F1  | Change the LED colour after a **Status** threshold is crossed                    |  ↓  | ≤ 10 s                             | ≤ 5 s                      |
| F2  | Publish a **Snapshot** at a fixed interval                                       |  →  | 60 s                               | configurable               |
| F3  | Deliver the expected **Snapshots** to the broker while Wi-Fi is up               |  ↑  | ≥ 99 % of minutes                  | ≥ 99.9 %                   |
| **Measure accurately** | | | | |
| F4  | CO₂ error against a reference (outdoor air ≈ 420 ppm, or another instrument)     |  ↓  | ≤ ±(50 ppm + 5 %) (SCD41 spec)     | same, held after 6 months  |
| F5  | Temperature / humidity error against a reference thermo-hygrometer, after offset |  ↓  | ≤ ±1 °C / ±5 %RH                   | ≤ ±0.5 °C                  |
| F6  | Untrusted **Readings** published (in **Warm-up**)                                |  ↓  | 0                                  | 0                          |
| **Stay at home** | | | | |
| F7  | Network destinations outside the owner's infrastructure (except NTP)             |  ↓  | 0                                  | 0                          |
| **Run unattended** | | | | |
| F8  | Time to resume publishing after a Wi-Fi or broker outage                         |  ↓  | ≤ 2 min after it ends              | ≤ 30 s                     |
| F9  | Days without manual intervention (no reset, no unplugging)                       |  ↑  | ≥ 30 days                          | ≥ 180 days                 |
| F10 | Update firmware without touching the **Monitor**, with automatic rollback        |  ↑  | USB only (OTA partitions in place) | OTA ≤ 5 min, rollback tested |
| **Cost little** | | | | |
| F11 | Parts cost of one **Monitor** (USB charger reused)                               |  ↓  | ≤ €120 (50 % of an AirLab)         | ≤ €100                     |
| **Learn** | | | | |
| F12 | Time to the first **Snapshot** received in `mosquitto_sub`                       |  ↓  | ≤ 3 weekends                       | —                          |

Left out on purpose: PM2.5 and VOC/NOx accuracy (no reference instrument available; the SEN55 spec is trusted), power draw (~1 W, about €2 a year), fan noise, and buffering **Snapshots** during an internet outage (deferred).

## 3. Competitive assessment

**Goal ratings** (0–5, perception):

| Goal | Airpo v1 (target) | AirLab | Do nothing |
|------|:-----------------:|:------:|:----------:|
| G1   |         3         |   5    |     1      |
| G2   |         4         |   4    |     0      |
| G3   |         5         |   1    |     5      |
| G4   |         3         |   5    |     5      |
| G6   |         4         |   1    |     5      |
| G5   |         5         |   0    |     0      |

**Function benchmarks:**

| Function | Airpo (target) | AirLab |
|----------|----------------|--------|
| F11      | ≤ €120         | €239 (€219 each for three or more), plus a power adapter |

**What this tells us:** the AirLab beats v1 on G1, the heaviest goal, because it has a screen and app alerts while v1 only has an LED. We accept the gap: the backend with **Alerts**, and later an e-paper screen, close it. No goal weight changed.

## 4. Cascade — Goals → Functions → How → Components

- **G1** Know at a glance when the air needs action  _W:10_
  - **F1** LED follows the **Status**  _↓ ≤ 10 s_
    - **How**: compute the **Status** on the **Monitor** every 5 s from the latest samples, with 5 % hysteresis
      - **Component**: `status` module (thresholds: CO₂ 800/1400 ppm, PM2.5 15/35 µg/m³, VOC 150/250, NOx 20/150)
      - **Component**: onboard WS2812 on GPIO8, driven through RMT
    - **How**: e-paper screen (deferred to v2, see T5)
  - **F2** Fixed **Snapshot** interval  _→ 60 s_
    - **How**: average each **Concentration** over the window, keep the latest value of each **Index**
      - **Component**: `snapshot` module (pure Rust, no ESP-IDF types)
- **G2** Trust the numbers  _W:8_
  - **F4** CO₂ error  _↓ ≤ ±(50 ppm + 5 %)_
    - **How**: SCD41 with ASC on, BMP280 pressure fed to it, forced **Calibration** at 420 ppm through a **Command**
      - **Component**: SCD41, BMP280 on a shared I²C bus over Qwiic/STEMMA cables
  - **F5** Temperature / humidity error  _↓ ≤ ±1 °C / ±5 %RH_
    - **How**: SEN55 values with a temperature offset stored in NVS; sensors 10–15 cm away from the ESP32, the ESP32 mounted below them
      - **Component**: SEN55, `settings` module (NVS)
  - **F6** No untrusted **Readings**  _↓ 0_
    - **How**: leave a **Measurement** out of the **Snapshot** while it is in **Warm-up** (PM ~1 min, VOC/NOx ~1 h)
      - **Component**: `snapshot` module
- **G3** Keep **Snapshots** at home  _W:8_
  - **F7** No third-party destinations  _↓ 0_
    - **How**: MQTT over TLS to a self-hosted broker ([ADR 0002](./docs/adr/0002-self-hosted-mqtt-json-snapshots.md))
      - **Component**: Mosquitto on Coolify (`broker/`: compose, `mosquitto.conf`, per-client ACL)
      - **Component**: `mqtt` module (`EspMqttClient`, ISRG Root X1 bundled)
    - **How**: managed cloud broker (rejected, see T2)
- **G4** Runs for weeks untouched  _W:7_
  - **F3** Deliver expected **Snapshots**  _↑ ≥ 99 %_ and **F8** resume after an outage  _↓ ≤ 2 min_
    - **How**: Wi-Fi and MQTT auto-reconnect with backoff; `availability` published as the Last Will; Home Assistant discovery retained
      - **Component**: `mqtt` module, `wifi` module
  - **F9** ≥ 30 days without intervention
    - **How**: mains power over USB-C, always on; hardware watchdog
      - **Component**: ESP32-C6-DevKitC-1 N8, ESP-IDF task watchdog
  - **F10** Update without touching it
    - **How**: v1 flashes over USB, then OTA triggered by a **Command**, with ESP-IDF rollback
      - **Component**: partition table with two 3 MB app slots, from the first flash
      - **Component**: `justfile` recipes `flash <monitor>` and `ota <monitor>`
- **G6** Cost less  _W:7_
  - **F11** Parts ≤ €120
    - **How**: 9 of 10 **Measurements**, no formaldehyde sensor; onboard LED instead of a screen
- **G5** Learn embedded Rust  _W:6_
  - **F12** First **Snapshot** in ≤ 3 weekends
    - **How**: Rust `std` on ESP-IDF ([ADR 0001](./docs/adr/0001-rust-std-on-esp-idf.md)); community driver crates for the sensors (`scd4x`, `sen5x-rs`, a BMP280 crate); secrets baked in at build time from `firmware/monitors/<monitor>.env`
      - **Component**: `firmware/` Cargo project

## 5. House — Goals × Functions

|          | F1 | F2 | F3  | F4  | F5 | F6  | F7 | F8 | F9 | F10 | F11 | F12 |
|----------|:--:|:--:|:---:|:---:|:--:|:---:|:--:|:--:|:--:|:---:|:---:|:---:|
| G1 (10)  |  9 |  3 |  3  |  9  |  1 |  3  |    |    |  3 |     |     |     |
| G2 (8)   |    |  1 |     |  9  |  9 |  9  |    |    |    |     |     |     |
| G3 (8)   |    |    |  3  |     |    |     |  9 |  3 |    |     |     |     |
| G4 (7)   |    |    |  9  |     |    |     |    |  9 |  9 |  9  |     |     |
| G6 (7)   |    |    |     |     |    |     |  3 |    |    |     |  9  |     |
| G5 (6)   |    |    |     |     |    |     |    |    |    |  3  |     |  9  |
| **Σ**    | 90 | 38 | 117 | 162 | 82 | 102 | 93 | 87 | 93 | 81  | 63  | 54  |
| **Rank** |  6 | 12 |  2  |  1  |  8 |  3  | 4= |  7 | 4= |  9  | 10  | 11  |

**Top engineering priorities (from importance):**

- **F4 (CO₂ accuracy) comes first, ahead of the LED itself.** CO₂ is the **Measurement** that most often sets the **Status**, so a wrong CO₂ value means a wrong LED. Effort goes to the SCD41: pressure compensation, ASC, forced **Calibration**, and keeping it away from heat.
- **F3 (reliable delivery) is second** and F8 (resume after an outage) seventh: a robust MQTT connection matters more than a v1 usually gets credit for.
- **F6 (Warm-up) is third:** little code, but it must be right.
- **F2 (interval) is last:** its exact value hardly matters.
