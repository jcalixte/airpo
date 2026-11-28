use crate::Fault;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Co2 {
    pub ppm: f32,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Pressure {
    pub hectopascals: f32,
}

/// One SEN55 reading. An `Option` field is `None` while the sensor reports it
/// as not available yet (the VOC/NOx algorithm's first seconds, for example).
#[derive(Clone, Copy, Debug, PartialEq, Default)]
pub struct AirQuality {
    pub pm1: f32,
    pub pm2_5: f32,
    pub pm4: f32,
    pub pm10: f32,
    pub voc_index: Option<f32>,
    pub nox_index: Option<f32>,
    pub temperature_celsius: Option<f32>,
    pub humidity_percent: Option<f32>,
}

/// Particulate concentrations are in µg/m³.
pub trait AirQualitySensor {
    /// `Ok(None)` when no new reading is ready since the last call. The
    /// driver starts measuring on the first call.
    fn air_quality(&mut self) -> Result<Option<AirQuality>, Fault>;
}

pub trait Co2Sensor {
    /// `Ok(None)` when no new reading is ready since the last call (the SCD41
    /// produces one every 5 s). The driver starts measuring on the first call.
    fn co2(&mut self) -> Result<Option<Co2>, Fault>;

    /// Lets the sensor correct its reading for altitude and weather.
    fn set_ambient_pressure(&mut self, pressure: Pressure) -> Result<(), Fault>;
}

pub trait Barometer {
    fn pressure(&mut self) -> Result<Pressure, Fault>;
}
