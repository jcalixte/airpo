use std::cell::{Cell, RefCell};
use std::rc::Rc;

use domain::{Measurement, PublishError, Snapshot, SnapshotPublisher, Status};
use hal::Fault;
use hal::air::{AirQuality, AirQualitySensor, Barometer, Co2, Co2Sensor, Pressure};
use hal::light::{Colour, IndicatorLight};

use super::*;

const EPOCH: u64 = 1_795_860_000;

/// What the stubs answer and what they recorded, shared between the test and
/// the stubs it hands to the Monitor.
#[derive(Clone, Default)]
struct Bench {
    co2: Rc<Cell<Option<f32>>>,
    co2_fails: Rc<Cell<bool>>,
    air: Rc<Cell<Option<AirQuality>>>,
    pressure: Rc<Cell<Option<f32>>>,
    publish_fails: Rc<Cell<bool>>,
    pressures_given: Rc<RefCell<Vec<Pressure>>>,
    colours: Rc<RefCell<Vec<Colour>>>,
    snapshots: Rc<RefCell<Vec<Snapshot>>>,
}

struct StubCo2Sensor(Bench);
struct StubAirQualitySensor(Bench);
struct StubBarometer(Bench);
struct StubLight(Bench);
struct StubPublisher(Bench);

impl Co2Sensor for StubCo2Sensor {
    fn co2(&mut self) -> Result<Option<Co2>, Fault> {
        if self.0.co2_fails.get() {
            return Err(Fault::new("no acknowledge"));
        }
        Ok(self.0.co2.get().map(|ppm| Co2 { ppm }))
    }

    fn set_ambient_pressure(&mut self, pressure: Pressure) -> Result<(), Fault> {
        self.0.pressures_given.borrow_mut().push(pressure);
        Ok(())
    }
}

impl AirQualitySensor for StubAirQualitySensor {
    fn air_quality(&mut self) -> Result<Option<AirQuality>, Fault> {
        Ok(self.0.air.get())
    }
}

impl Barometer for StubBarometer {
    fn pressure(&mut self) -> Result<Pressure, Fault> {
        self.0
            .pressure
            .get()
            .map(|hectopascals| Pressure { hectopascals })
            .ok_or_else(|| Fault::new("no BMP280"))
    }
}

impl IndicatorLight for StubLight {
    fn show(&mut self, colour: Colour) -> Result<(), Fault> {
        self.0.colours.borrow_mut().push(colour);
        Ok(())
    }
}

impl SnapshotPublisher for StubPublisher {
    fn publish(&mut self, snapshot: &Snapshot) -> Result<(), PublishError> {
        if self.0.publish_fails.get() {
            return Err(PublishError("broker unreachable".into()));
        }
        self.0.snapshots.borrow_mut().push(snapshot.clone());
        Ok(())
    }
}

type TestMonitor =
    Monitor<StubCo2Sensor, StubAirQualitySensor, StubBarometer, StubLight, StubPublisher>;

fn monitor(bench: &Bench) -> TestMonitor {
    Monitor::new(
        Sensors {
            co2: StubCo2Sensor(bench.clone()),
            air: StubAirQualitySensor(bench.clone()),
            barometer: StubBarometer(bench.clone()),
        },
        StubLight(bench.clone()),
        StubPublisher(bench.clone()),
    )
}

fn at(uptime_secs: u64) -> Moment {
    Moment {
        uptime_secs,
        unix_secs: EPOCH + uptime_secs,
    }
}

/// Ticks every `TICK_SECS` from `from` to `to`, both included.
fn run(m: &mut TestMonitor, from: u64, to: u64) {
    let mut uptime = from;
    while uptime <= to {
        m.tick(at(uptime));
        uptime += TICK_SECS;
    }
}

fn last_colour(bench: &Bench) -> Option<Colour> {
    bench.colours.borrow().last().copied()
}

fn air(pm2_5: f32, voc_index: f32) -> AirQuality {
    AirQuality {
        pm2_5,
        voc_index: Some(voc_index),
        temperature_celsius: Some(21.5),
        humidity_percent: Some(45.0),
        ..AirQuality::default()
    }
}

#[test]
fn light_shows_poor_on_the_first_tick_above_the_threshold() {
    let bench = Bench::default();
    bench.co2.set(Some(1500.0));
    let mut m = monitor(&bench);
    m.tick(at(5));
    assert_eq!(last_colour(&bench), Some(status_colour(Status::Poor)));
}

#[test]
fn publishes_one_snapshot_per_minute() {
    let bench = Bench::default();
    bench.co2.set(Some(600.0));
    let mut m = monitor(&bench);
    run(&mut m, 5, 120);
    let snapshots = bench.snapshots.borrow();
    assert_eq!(snapshots.len(), 2);
    assert_eq!(snapshots[0].unix_secs, EPOCH + 60);
}

#[test]
fn snapshot_averages_co2_over_the_minute() {
    let bench = Bench::default();
    let mut m = monitor(&bench);
    bench.co2.set(Some(600.0));
    run(&mut m, 5, 30);
    bench.co2.set(Some(900.0));
    run(&mut m, 35, 60);
    assert_eq!(
        bench.snapshots.borrow()[0].reading(Measurement::Co2),
        Some(750.0)
    );
}

#[test]
fn voc_in_warm_up_is_left_out_and_does_not_set_the_status() {
    let bench = Bench::default();
    bench.air.set(Some(air(5.0, 400.0)));
    let mut m = monitor(&bench);
    run(&mut m, 5, 60);
    let snapshot = &bench.snapshots.borrow()[0];
    assert_eq!(snapshot.reading(Measurement::VocIndex), None);
    assert_eq!(snapshot.reading(Measurement::Pm2_5), Some(5.0));
    assert_eq!(snapshot.status, Status::Good);
    assert_eq!(last_colour(&bench), Some(status_colour(Status::Good)));
}

#[test]
fn voc_sets_the_status_once_warm() {
    let bench = Bench::default();
    bench.air.set(Some(air(5.0, 400.0)));
    let mut m = monitor(&bench);
    m.tick(at(3600));
    assert_eq!(last_colour(&bench), Some(status_colour(Status::Poor)));
    assert_eq!(
        bench.snapshots.borrow()[0].reading(Measurement::VocIndex),
        Some(400.0)
    );
}

#[test]
fn temperature_and_humidity_come_from_the_sen55() {
    let bench = Bench::default();
    bench.air.set(Some(air(5.0, 100.0)));
    let mut m = monitor(&bench);
    run(&mut m, 5, 60);
    let snapshot = &bench.snapshots.borrow()[0];
    assert_eq!(snapshot.reading(Measurement::Temperature), Some(21.5));
    assert_eq!(snapshot.reading(Measurement::Humidity), Some(45.0));
}

#[test]
fn pressure_is_published_and_given_to_the_co2_sensor() {
    let bench = Bench::default();
    bench.pressure.set(Some(1013.2));
    let mut m = monitor(&bench);
    run(&mut m, 5, 60);
    assert_eq!(bench.pressures_given.borrow().len(), 12);
    assert_eq!(
        bench.snapshots.borrow()[0].reading(Measurement::Pressure),
        Some(1013.2)
    );
}

#[test]
fn a_failing_sensor_does_not_stop_the_others() {
    let bench = Bench::default();
    bench.co2_fails.set(true);
    bench.air.set(Some(air(5.0, 100.0)));
    let mut m = monitor(&bench);
    run(&mut m, 5, 60);
    let snapshot = &bench.snapshots.borrow()[0];
    assert_eq!(snapshot.reading(Measurement::Co2), None);
    assert_eq!(snapshot.reading(Measurement::Pm2_5), Some(5.0));
}

#[test]
fn a_failed_publish_does_not_stop_the_next_one() {
    let bench = Bench::default();
    bench.co2.set(Some(600.0));
    let mut m = monitor(&bench);
    bench.publish_fails.set(true);
    run(&mut m, 5, 60);
    bench.publish_fails.set(false);
    run(&mut m, 65, 120);
    assert_eq!(bench.snapshots.borrow().len(), 1);
    assert_eq!(bench.snapshots.borrow()[0].unix_secs, EPOCH + 120);
}
