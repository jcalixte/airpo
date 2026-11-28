use core::time::Duration;

use anyhow::Result;
use esp_idf_svc::hal::gpio::OutputPin;
use esp_idf_svc::hal::rmt::config::TransmitConfig;
use esp_idf_svc::hal::rmt::{FixedLengthSignal, PinState, Pulse, RmtChannel, TxRmtDriver};
use hal::Fault;
use hal::light::{Colour, IndicatorLight};

/// A WS2812 RGB LED driven by RMT (the DevKitC-1's onboard one is on GPIO8).
pub struct Ws2812 {
    tx: TxRmtDriver<'static>,
    shown: Option<Colour>,
}

impl Ws2812 {
    pub fn new(channel: impl RmtChannel + 'static, pin: impl OutputPin + 'static) -> Result<Self> {
        let config = TransmitConfig::new().clock_divider(1);
        Ok(Self {
            tx: TxRmtDriver::new(channel, pin, &config)?,
            shown: None,
        })
    }

    fn send(&mut self, colour: Colour) -> Result<()> {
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
        let grb =
            (u32::from(colour.green) << 16) | (u32::from(colour.red) << 8) | u32::from(colour.blue);
        let mut signal = FixedLengthSignal::<24>::new();
        for i in 0..24 {
            let bit = grb & (1 << (23 - i)) != 0;
            signal.set(i, if bit { &one } else { &zero })?;
        }
        self.tx.start_blocking(&signal)?;
        Ok(())
    }
}

impl IndicatorLight for Ws2812 {
    fn show(&mut self, colour: Colour) -> Result<(), Fault> {
        if self.shown == Some(colour) {
            return Ok(());
        }
        self.send(colour)
            .map_err(|e| Fault::new(format!("WS2812: {e}")))?;
        self.shown = Some(colour);
        Ok(())
    }
}
