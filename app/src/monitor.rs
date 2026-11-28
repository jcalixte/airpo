use domain::{Measurement, SnapshotPublisher, SnapshotWindow, StatusTracker, WarmUp};
use hal::air::{AirQualitySensor, Barometer, Co2Sensor};
use hal::light::IndicatorLight;

use crate::faults::FaultLog;
use crate::indicator::status_colour;

/// Sensor read and light refresh period (DESIGN.md F1: ≤ 10 s).
pub const TICK_SECS: u64 = 5;
/// DESIGN.md F2.
pub const SNAPSHOT_INTERVAL_SECS: u64 = 60;

#[derive(Clone, Copy, Debug)]
pub struct Moment {
    pub uptime_secs: u64,
    pub unix_secs: u64,
}

pub struct Sensors<C, A, B> {
    pub co2: C,
    pub air: A,
    pub barometer: B,
}

pub struct Monitor<C, A, B, L, P> {
    sensors: Sensors<C, A, B>,
    light: L,
    publisher: P,
    window: SnapshotWindow,
    tracker: StatusTracker,
    last_snapshot_uptime: u64,
    faults: FaultLog,
}

impl<C, A, B, L, P> Monitor<C, A, B, L, P>
where
    C: Co2Sensor,
    A: AirQualitySensor,
    B: Barometer,
    L: IndicatorLight,
    P: SnapshotPublisher,
{
    pub fn new(sensors: Sensors<C, A, B>, light: L, publisher: P) -> Self {
        Self {
            sensors,
            light,
            publisher,
            window: SnapshotWindow::new(),
            tracker: StatusTracker::new(),
            last_snapshot_uptime: 0,
            faults: FaultLog::default(),
        }
    }

    pub fn tick(&mut self, now: Moment) {
        let warm_up = WarmUp {
            uptime_secs: now.uptime_secs,
        };
        self.read_sensors(warm_up);

        let colour = status_colour(self.tracker.status());
        let shown = self.light.show(colour);
        self.faults.record("light", shown);

        if now.uptime_secs.saturating_sub(self.last_snapshot_uptime) >= SNAPSHOT_INTERVAL_SECS {
            self.last_snapshot_uptime = now.uptime_secs;
            let snapshot = self
                .window
                .close(now.unix_secs, warm_up, self.tracker.status());
            let published = self.publisher.publish(&snapshot);
            self.faults.record("publish", published);
        }
    }

    fn read_sensors(&mut self, warm_up: WarmUp) {
        let pressure = self.sensors.barometer.pressure();
        if let Some(pressure) = self.faults.record("BMP280", pressure) {
            self.sample(warm_up, Measurement::Pressure, pressure.hectopascals);
            let compensated = self.sensors.co2.set_ambient_pressure(pressure);
            self.faults
                .record("SCD41 pressure compensation", compensated);
        }

        let co2 = self.sensors.co2.co2();
        if let Some(Some(co2)) = self.faults.record("SCD41", co2) {
            self.sample(warm_up, Measurement::Co2, co2.ppm);
        }

        let air = self.sensors.air.air_quality();
        if let Some(Some(air)) = self.faults.record("SEN55", air) {
            self.sample(warm_up, Measurement::Pm1, air.pm1);
            self.sample(warm_up, Measurement::Pm2_5, air.pm2_5);
            self.sample(warm_up, Measurement::Pm4, air.pm4);
            self.sample(warm_up, Measurement::Pm10, air.pm10);
            for (m, value) in [
                (Measurement::VocIndex, air.voc_index),
                (Measurement::NoxIndex, air.nox_index),
                (Measurement::Temperature, air.temperature_celsius),
                (Measurement::Humidity, air.humidity_percent),
            ] {
                if let Some(value) = value {
                    self.sample(warm_up, m, value);
                }
            }
        }
    }

    fn sample(&mut self, warm_up: WarmUp, m: Measurement, value: f32) {
        self.window.add(m, value);
        if warm_up.is_warm(m) {
            self.tracker.update(m, value);
        }
    }
}

#[cfg(test)]
mod tests;
