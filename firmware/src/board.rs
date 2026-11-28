//! ESP32-C6-DevKitC-1 N8: which chip is on which pin. The only file that
//! knows. Wiring: docs/BOM.md.

use anyhow::Result;
use drivers::SharedI2c;
use drivers::bmp280::Bmp280;
use drivers::scd41::Scd41;
use drivers::sen55::Sen55;
use esp_idf_svc::hal::delay::Delay;
use esp_idf_svc::hal::i2c::{I2cConfig, I2cDriver};
use esp_idf_svc::hal::modem::Modem;
use esp_idf_svc::hal::peripherals::Peripherals;
use esp_idf_svc::hal::units::FromValueType;

use crate::led::Ws2812;

pub type Bus = SharedI2c<I2cDriver<'static>>;

pub struct Board {
    pub co2: Scd41<Bus, Delay>,
    pub air: Sen55<Bus, Delay>,
    pub barometer: Bmp280<Bus>,
    pub light: Ws2812,
    pub modem: Modem<'static>,
}

impl Board {
    pub fn new(p: Peripherals) -> Result<Self> {
        let config = I2cConfig::new().baudrate(100.kHz().into());
        let i2c = I2cDriver::new(p.i2c0, p.pins.gpio6, p.pins.gpio7, &config)?;
        let bus = SharedI2c::new(i2c);
        Ok(Self {
            co2: Scd41::new(bus.clone(), Delay::new_default()),
            air: Sen55::new(bus.clone(), Delay::new_default()),
            barometer: Bmp280::new(bus),
            light: Ws2812::new(p.rmt.channel0, p.pins.gpio8)?,
            modem: p.modem,
        })
    }
}
