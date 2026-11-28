mod config;
mod led;
mod mqtt;
mod ota;
mod sensors;
mod wifi;

use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use anyhow::Result;
use domain::{SnapshotWindow, StatusTracker, WarmUp};
use esp_idf_svc::eventloop::EspSystemEventLoop;
use esp_idf_svc::hal::delay::FreeRtos;
use esp_idf_svc::hal::peripherals::Peripherals;
use esp_idf_svc::log::EspLogger;
use esp_idf_svc::nvs::EspDefaultNvsPartition;
use esp_idf_svc::sntp::{EspSntp, SyncStatus};

use led::Led;

/// Sensor read and LED refresh period (F1: LED follows the Status within 10 s).
const TICK: Duration = Duration::from_secs(5);
/// F2.
const SNAPSHOT_INTERVAL: Duration = Duration::from_secs(60);
const SNTP_TIMEOUT: Duration = Duration::from_secs(30);

fn main() {
    esp_idf_svc::sys::link_patches();
    EspLogger::initialize_default();
    log::info!(
        "airpo {} ({}) monitor={}",
        config::VERSION,
        config::BUILD_GIT,
        config::MONITOR_NAME
    );
    if let Err(e) = run() {
        log::error!("fatal: {e:#}; restarting in 10 s");
        FreeRtos::delay_ms(10_000);
        esp_idf_svc::hal::reset::restart();
    }
}

fn run() -> Result<()> {
    config::check()?;
    let p = Peripherals::take()?;
    let sysloop = EspSystemEventLoop::take()?;
    let nvs = EspDefaultNvsPartition::take()?;

    let mut led = Led::new(p.rmt.channel0, p.pins.gpio8)?;
    led.show(led::BOOTING)?;

    let mut sensors = sensors::Sensors::new(p.i2c0, p.pins.gpio6, p.pins.gpio7)?;
    let mut wifi = match wifi::connect(p.modem, sysloop, nvs) {
        Ok(w) => w,
        Err(e) => {
            let _ = led.show(led::ERROR);
            return Err(e);
        }
    };
    let _sntp = sync_clock()?;
    let mut publisher = mqtt::Publisher::connect(config::MONITOR_NAME)?;
    ota::mark_running_firmware_valid();

    let boot = Instant::now();
    let mut window = SnapshotWindow::new();
    let mut tracker = StatusTracker::new();
    let mut last_snapshot = Instant::now();

    loop {
        let warm_up = WarmUp {
            uptime_secs: boot.elapsed().as_secs(),
        };
        match sensors.read() {
            Ok(samples) => {
                for (m, v) in samples {
                    window.add(m, v);
                    if warm_up.is_warm(m) {
                        tracker.update(m, v);
                    }
                }
            }
            Err(e) => log::warn!("sensor read failed: {e:#}"),
        }
        if let Err(e) = led.show(led::status_colour(tracker.status())) {
            log::warn!("LED: {e:#}");
        }

        if last_snapshot.elapsed() >= SNAPSHOT_INTERVAL {
            last_snapshot = Instant::now();
            wifi::ensure_connected(&mut wifi);
            let snapshot = window.close(unix_now(), warm_up, tracker.status());
            if let Err(e) = publisher.publish(&snapshot) {
                log::warn!("publish failed: {e:#}");
            }
        }

        FreeRtos::delay_ms(TICK.as_millis() as u32);
    }
}

/// Snapshots carry wall-clock timestamps, so wait for SNTP before the first.
fn sync_clock() -> Result<EspSntp<'static>> {
    let sntp = EspSntp::new_default()?;
    let start = Instant::now();
    while sntp.get_sync_status() != SyncStatus::Completed {
        if start.elapsed() > SNTP_TIMEOUT {
            log::warn!(
                "SNTP not synced after {SNTP_TIMEOUT:?}; timestamps will be wrong until it is"
            );
            break;
        }
        FreeRtos::delay_ms(250);
    }
    Ok(sntp)
}

fn unix_now() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}
