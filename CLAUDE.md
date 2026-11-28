# Airpo

## Who writes what

Julien has never written Rust before this project. He learns it on two
slices only, and writes that code himself:

1. `drivers/src/` — `sensirion.rs`, `bmp280.rs`, `scd41.rs`, `sen55.rs`
   (the sensor chips, test-first on the host).
2. `firmware/src/mqtt.rs` (MQTT over TLS, Last Will, Commands).

Learning order, easiest first: `sensirion::crc8` (functions, integers, loops,
bit operations) → BMP280 compensation (structs, floats) → SCD41 decoding
(slices, `Result`, `?`) → SCD41 over I²C (traits, generics already in place)
→ SEN55 → `mqtt.rs` (closures, callbacks, ESP-IDF). Each file lists its rungs
at the top, with an `#[ignore]`d acceptance test for the first ones.

In those files: teach one Rust concept at a time, in plain words, with the
smallest example that runs; review what he wrote; never write the code for
him unless he asks. Everything else (`domain`, `hal`, `app`, Wi-Fi, LED, OTA,
build, broker, justfiles) is written by Claude.

## Layers

`domain` ← `app` → `hal` ← `drivers`; `firmware` wires them on the board.
`domain` and `hal` depend on nothing; only `firmware/src/board.rs` knows
which chip is on which pin. Everything except `firmware` builds and is tested
on the host: `just test`. A new dependency in another direction is a design
change: update `README.md` (Layout) first.

## Tests

Test doubles are named by kind, in Martin Fowler's terms, then what they
replace: `StubI2c`, `StubCo2Sensor`. A `Stub` answers what it was told and
may record its calls.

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
