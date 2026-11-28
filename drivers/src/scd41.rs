//! Sensirion SCD41 photoacoustic CO₂ sensor, I²C address 0x62.
//!
//! Learning slice, yours to write, test first with `testing::StubI2c`:
//!
//! 1. Decode a `read_measurement` response (3 words with their CRCs: CO₂ in
//!    ppm, then temperature and humidity, which the Monitor ignores: they
//!    come from the SEN55, DESIGN.md F5).
//! 2. First call to `co2`: send `start_periodic_measurement` (0x21B1).
//! 3. Each call: `get_data_ready_status` (0xE4B8; ready when the low 11 bits
//!    are not all 0), then `read_measurement` (0xEC05). Both need 1 ms
//!    between the write and the read.
//! 4. `set_ambient_pressure` (0xE000) with the pressure in hPa as one word.
//!
//! Then flash and check the serial log: CO₂ near 420 ppm at an open window.

use embedded_hal::delay::DelayNs;
use embedded_hal::i2c::I2c;
use hal::Fault;
use hal::air::{Co2, Co2Sensor, Pressure};

pub const ADDRESS: u8 = 0x62;

pub struct Scd41<I2C, D> {
    _i2c: I2C,
    _delay: D,
}

impl<I2C: I2c, D: DelayNs> Scd41<I2C, D> {
    pub fn new(i2c: I2C, delay: D) -> Self {
        Self {
            _i2c: i2c,
            _delay: delay,
        }
    }
}

impl<I2C: I2c, D: DelayNs> Co2Sensor for Scd41<I2C, D> {
    fn co2(&mut self) -> Result<Option<Co2>, Fault> {
        Err(Fault::new(
            "SCD41 driver not written yet (drivers/src/scd41.rs)",
        ))
    }

    fn set_ambient_pressure(&mut self, _pressure: Pressure) -> Result<(), Fault> {
        Err(Fault::new(
            "SCD41 driver not written yet (drivers/src/scd41.rs)",
        ))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sensirion::crc8;
    use crate::testing::{NoDelay, StubI2c};

    fn word(value: u16) -> [u8; 3] {
        let [hi, lo] = value.to_be_bytes();
        [hi, lo, crc8([hi, lo])]
    }

    #[test]
    #[ignore = "rungs 1-3: SCD41 reads CO₂"]
    fn reads_co2_once_data_is_ready() {
        let mut bus = StubI2c::new();
        bus.respond(ADDRESS, &word(0x8006));
        let measurement: Vec<u8> = [word(500), word(0x6667), word(0x5EB9)].concat();
        bus.respond(ADDRESS, &measurement);
        let mut scd41 = Scd41::new(bus, NoDelay);
        assert_eq!(scd41.co2(), Ok(Some(Co2 { ppm: 500.0 })));
    }
}
