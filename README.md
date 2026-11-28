# Airpo

A DIY indoor air-quality monitor built on an ESP32, an open, self-hosted alternative to commercial "10-in-1" monitors.

## Layout

```
domain/    Measurement, Snapshot, Status, topics; the SnapshotPublisher contract
hal/       hardware contracts in product units: Co2Sensor, AirQualitySensor, Barometer, IndicatorLight
drivers/   SCD41, SEN55, BMP280 over a shared I²C bus (generic over embedded-hal)
app/       the Monitor loop: sensors → Status light → a Snapshot every minute
firmware/  the ESP32-C6 composition root: board pins, Wi-Fi, LED, MQTT, OTA
broker/    Mosquitto on Coolify
```

`domain` ← `app` → `hal` ← `drivers`. Everything but `firmware` is tested on the host.

## Develop

```bash
just test                 # host tests: domain, hal, drivers, app
just fw::build salon      # firmware for the Monitor "salon" (bakes firmware/monitors/salon.env)
just fw::flash salon      # USB flash onto the OTA layout, then serial monitor
just fw::monitor          # serial monitor only
just sub                  # watch airpo/# on the broker (needs .env, see .env.example)
```

Firmware toolchain: Rust nightly with `rust-src` (from `firmware/rust-toolchain.toml`),
`cargo install ldproxy espflash`, and Python 3 with `venv` for ESP-IDF (fetched on the
first build). If bindgen cannot find libclang, run `espup install --targets esp32c6`.

<!-- docs:start -->
## Documentation

- [CONTEXT.md](./CONTEXT.md): ubiquitous language (Monitor, Snapshot, Status…)
- [DESIGN.md](./DESIGN.md): v1 goal-driven design (QFD)
- [broker/README.md](./broker/README.md): deploying the MQTT broker on Coolify
- [docs/BOM.md](./docs/BOM.md): parts and wiring for one Monitor
- [ADR 0001: Rust `std` on ESP-IDF, not bare-metal `no_std`](./docs/adr/0001-rust-std-on-esp-idf.md)
- [ADR 0002: self-hosted MQTT broker, one JSON message per Snapshot](./docs/adr/0002-self-hosted-mqtt-json-snapshots.md)
<!-- docs:end -->
