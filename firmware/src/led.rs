use core::time::Duration;

use anyhow::Result;
use domain::Status;
use esp_idf_svc::hal::gpio::OutputPin;
use esp_idf_svc::hal::rmt::config::TransmitConfig;
use esp_idf_svc::hal::rmt::{FixedLengthSignal, PinState, Pulse, RmtChannel, TxRmtDriver};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Rgb(pub u8, pub u8, pub u8);

/// The onboard WS2812 is blinding at full power; these sit around 10 %.
pub const BOOTING: Rgb = Rgb(0, 0, 24);
pub const ERROR: Rgb = Rgb(24, 0, 24);

pub fn status_colour(status: Status) -> Rgb {
    match status {
        Status::Good => Rgb(0, 24, 0),
        Status::Moderate => Rgb(24, 10, 0),
        Status::Poor => Rgb(24, 0, 0),
    }
}

/// Onboard WS2812 of the ESP32-C6-DevKitC-1 (GPIO8), driven by RMT.
pub struct Led {
    tx: TxRmtDriver<'static>,
    shown: Option<Rgb>,
}

impl Led {
    pub fn new(channel: impl RmtChannel + 'static, pin: impl OutputPin + 'static) -> Result<Self> {
        let config = TransmitConfig::new().clock_divider(1);
        Ok(Self {
            tx: TxRmtDriver::new(channel, pin, &config)?,
            shown: None,
        })
    }

    pub fn show(&mut self, colour: Rgb) -> Result<()> {
        if self.shown == Some(colour) {
            return Ok(());
        }
        let Rgb(r, g, b) = colour;
        // WS2812 bit timings (datasheet): 0 = 350 ns high / 800 ns low,
        // 1 = 700 ns high / 600 ns low. Colour order on the wire is G, R, B.
        let hz = self.tx.counter_clock()?;
        let ns = Duration::from_nanos;
        let zero = (
            Pulse::new_with_duration(hz, PinState::High, &ns(350))?,
            Pulse::new_with_duration(hz, PinState::Low, &ns(800))?,
        );
        let one = (
            Pulse::new_with_duration(hz, PinState::High, &ns(700))?,
            Pulse::new_with_duration(hz, PinState::Low, &ns(600))?,
        );
        let grb = (u32::from(g) << 16) | (u32::from(r) << 8) | u32::from(b);
        let mut signal = FixedLengthSignal::<24>::new();
        for i in 0..24 {
            let bit = grb & (1 << (23 - i)) != 0;
            signal.set(i, if bit { &one } else { &zero })?;
        }
        self.tx.start_blocking(&signal)?;
        self.shown = Some(colour);
        Ok(())
    }
}
