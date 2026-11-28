#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Measurement {
    Co2,
    Pm1,
    Pm2_5,
    Pm4,
    Pm10,
    VocIndex,
    NoxIndex,
    Temperature,
    Humidity,
    Pressure,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    Concentration,
    Index,
}

impl Measurement {
    /// Snapshot JSON order.
    pub const ALL: [Measurement; 10] = [
        Measurement::Co2,
        Measurement::Pm1,
        Measurement::Pm2_5,
        Measurement::Pm4,
        Measurement::Pm10,
        Measurement::VocIndex,
        Measurement::NoxIndex,
        Measurement::Temperature,
        Measurement::Humidity,
        Measurement::Pressure,
    ];

    /// Field name in the Snapshot JSON; part of the MQTT contract (ADR 0002).
    pub fn key(self) -> &'static str {
        match self {
            Measurement::Co2 => "co2",
            Measurement::Pm1 => "pm1",
            Measurement::Pm2_5 => "pm2_5",
            Measurement::Pm4 => "pm4",
            Measurement::Pm10 => "pm10",
            Measurement::VocIndex => "voc_index",
            Measurement::NoxIndex => "nox_index",
            Measurement::Temperature => "temperature",
            Measurement::Humidity => "humidity",
            Measurement::Pressure => "pressure",
        }
    }

    pub fn kind(self) -> Kind {
        match self {
            Measurement::VocIndex | Measurement::NoxIndex => Kind::Index,
            _ => Kind::Concentration,
        }
    }

    pub fn unit(self) -> Option<&'static str> {
        match self {
            Measurement::Co2 => Some("ppm"),
            Measurement::Pm1 | Measurement::Pm2_5 | Measurement::Pm4 | Measurement::Pm10 => {
                Some("µg/m³")
            }
            Measurement::VocIndex | Measurement::NoxIndex => None,
            Measurement::Temperature => Some("°C"),
            Measurement::Humidity => Some("%"),
            Measurement::Pressure => Some("hPa"),
        }
    }

    /// Decimal places published in the Snapshot.
    pub fn decimals(self) -> usize {
        match self {
            Measurement::Co2 | Measurement::VocIndex | Measurement::NoxIndex => 0,
            _ => 1,
        }
    }

    /// Seconds after boot before the Measurement is trustworthy (Warm-up).
    /// SEN55 datasheet: PM settles within ~1 min; the VOC/NOx algorithm needs
    /// ~1 h to learn its baseline.
    pub fn warm_up_secs(self) -> u64 {
        match self {
            Measurement::Pm1 | Measurement::Pm2_5 | Measurement::Pm4 | Measurement::Pm10 => 60,
            Measurement::VocIndex | Measurement::NoxIndex => 3600,
            _ => 0,
        }
    }
}
