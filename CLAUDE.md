# Airpo

## Who writes what

Julien is learning embedded Rust on two slices only: `firmware/src/sensors.rs`
(I²C, SCD41, SEN55, BMP280) and `firmware/src/mqtt.rs` (MQTT over TLS,
Last Will, Commands). In those two files, teach and review: Julien writes the
code. Everything else (domain crate, Wi-Fi, LED, OTA, build, justfiles) is
written by Claude.

## Flashing

Never flash a Monitor (`just fw::flash`, `espflash`). Julien flashes on his
side. Building and `just test` are fine.

## Language

Use the terms in `CONTEXT.md` verbatim in code, tests and commits (Monitor,
Snapshot, Reading, Measurement, Status, Warm-up, Command…).

## Comments

A comment earns its place only for hardware semantics (bit timings, I²C
addresses, register meanings), a hazard no test can encode, or a contract a
caller must respect. Rationale lives in `DESIGN.md` or `docs/adr/`.

## Docs describe the present

State what is, never what was. No migration trails or obituaries; git keeps
the past.
