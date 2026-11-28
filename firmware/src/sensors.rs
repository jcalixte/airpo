//! SCD41 + SEN55 + BMP280 on one I²C bus (SDA = GPIO6, SCL = GPIO7).
//!
//! Learning slice: this module is yours to write. It compiles and returns no
//! samples, so the rest of the firmware already runs (LED, Wi-Fi, Snapshot
//! logging). Rungs, one at a time:
//!
//! 1. Build an `I2cDriver` (100 kHz) and scan addresses 0x08..0x78: expect
//!    0x62 (SCD41), 0x69 (SEN55), 0x76 or 0x77 (BMP280).
//! 2. SCD41: start periodic measurement, read CO₂ every 5 s.
//! 3. Share the bus between three drivers (`embedded-hal-bus`).
//! 4. SEN55: PM1/2.5/4/10, VOC/NOx Index, temperature, humidity.
//! 5. BMP280: pressure, then feed it to the SCD41 (ambient pressure compensation).
//!
//! Temperature and humidity come from the SEN55 only; the SCD41's are dropped
//! (DESIGN.md §4, F5).

use anyhow::Result;
use domain::Measurement;
use esp_idf_svc::hal::gpio::{Gpio6, Gpio7};
use esp_idf_svc::hal::i2c::I2C0;

pub struct Sensors {
    _i2c: I2C0<'static>,
    _sda: Gpio6<'static>,
    _scl: Gpio7<'static>,
}

impl Sensors {
    pub fn new(i2c: I2C0<'static>, sda: Gpio6<'static>, scl: Gpio7<'static>) -> Result<Self> {
        log::warn!("sensors: not wired yet (firmware/src/sensors.rs)");
        Ok(Self {
            _i2c: i2c,
            _sda: sda,
            _scl: scl,
        })
    }

    /// Latest sample of each Measurement the sensors produced since the last
    /// call. Called every 5 s.
    pub fn read(&mut self) -> Result<Vec<(Measurement, f32)>> {
        Ok(Vec::new())
    }
}
