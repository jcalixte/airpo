//! ESP32-C6-DevKitC-1 N8: which chip is on which pin. The only file that
//! knows. Wiring: docs/BOM.md.

use anyhow::Result;
use drivers::SharedI2c;
use drivers::bmp280::Bmp280;
use drivers::scd41::Scd41;
use drivers::sen55::Sen55;
use esp_idf_svc::hal::delay::{Delay, TickType};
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
        let mut i2c = I2cDriver::new(p.i2c0, p.pins.gpio6, p.pins.gpio7, &config)?;
        scan(&mut i2c);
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

const EXPECTED: [(u8, &str); 3] = [(0x62, "SCD41"), (0x69, "SEN55"), (0x76, "BMP280")];

/// Logs every address that ACKs an empty write, then each expected chip
/// that stayed silent. Wiring check for the breadboard (docs/BOM.md).
fn scan(i2c: &mut I2cDriver<'_>) {
    let timeout = TickType::new_millis(20).ticks();
    let found: Vec<u8> = (0x08..0x78)
        .filter(|&addr| i2c.write(addr, &[], timeout).is_ok())
        .collect();
    let list: Vec<String> = found.iter().map(|a| format!("0x{a:02x}")).collect();
    log::info!("I2C scan: [{}]", list.join(", "));
    for (addr, chip) in EXPECTED {
        if !found.contains(&addr) {
            log::warn!("I2C scan: no {chip} at 0x{addr:02x}");
        }
    }
}
