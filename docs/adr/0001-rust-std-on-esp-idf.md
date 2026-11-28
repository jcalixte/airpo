# Rust `std` on ESP-IDF, not bare-metal `no_std`

The **Monitor** firmware is written in Rust on top of ESP-IDF (`esp-idf-svc` / `esp-idf-hal`), not with the bare-metal `esp-hal` + Embassy stack. Each **Monitor** has to publish **Snapshots** over MQTT with TLS to a public broker (see [ADR 0002](./0002-self-hosted-mqtt-json-snapshots.md)). ESP-IDF ships a mature MQTT client on mbedTLS, plus SNTP, NVS and OTA with rollback, while the `no_std` side still needs `rust-mqtt` plus `embedded-tls` or `esp-mbedtls` wired together by hand. The goal is to learn Rust and the **Sensors**, not to build TLS plumbing.

## Consequences

- Builds are heavy: a C toolchain plus ESP-IDF, and a slow first build.
- The ESP32-C6 (RISC-V) was picked partly so that `espup` and the Xtensa toolchain fork aren't needed.
- Keep the sensor-to-**Snapshot** logic free of ESP-IDF types so a later `no_std` rewrite can reuse it.
