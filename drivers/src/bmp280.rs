//! Bosch BMP280 barometer, I²C address 0x76 (0x77 with SDO high).
//!
//! Learning slice, yours to write, test first:
//!
//! 1. The compensation formulas (datasheet §3.11.3): raw temperature and
//!    pressure plus the 12 calibration values give °C and Pa. The test below
//!    is the datasheet's worked example (§3.12).
//! 2. First call: check the chip id (register 0xD0 reads 0x58), read the
//!    calibration (0x88..=0x9F, little-endian), set normal mode in ctrl_meas
//!    (0xF4).
//! 3. Each call: read 0xF7..=0xFC (pressure then temperature, 20 bits each).

use embedded_hal::i2c::I2c;
use hal::Fault;
use hal::air::{Barometer, Pressure};

pub const ADDRESS: u8 = 0x76;

pub struct Bmp280<I2C> {
    _i2c: I2C,
}

impl<I2C: I2c> Bmp280<I2C> {
    pub fn new(i2c: I2C) -> Self {
        Self { _i2c: i2c }
    }
}

impl<I2C: I2c> Barometer for Bmp280<I2C> {
    fn pressure(&mut self) -> Result<Pressure, Fault> {
        Err(Fault::new(
            "BMP280 driver not written yet (drivers/src/bmp280.rs)",
        ))
    }
}

#[cfg(test)]
mod tests {
    #[test]
    #[ignore = "rung 1: BMP280 compensation"]
    fn compensates_the_datasheet_example() {
        // dig_T1..T3 = 27504, 26435, -1000
        // dig_P1..P9 = 36477, -10685, 3024, 2855, 140, -7, 15500, -14600, 6000
        // raw temperature 519888 → 25.08 °C; raw pressure 415148 → 100653.27 Pa
        let expected_pascals: f64 = 100_653.27;
        let computed_pascals: f64 = 0.0;
        assert!((computed_pascals - expected_pascals).abs() < 1.0);
    }
}
