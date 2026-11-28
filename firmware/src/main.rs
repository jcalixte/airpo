//! Composition root: builds the board, joins the network, and runs
//! `app::Monitor` every `app::TICK_SECS`.

mod board;
mod config;
mod led;
mod mqtt;
mod ota;
mod wifi;

use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use anyhow::Result;
use app::{Moment, Monitor, SNAPSHOT_INTERVAL_SECS, Sensors, TICK_SECS};
use esp_idf_svc::eventloop::EspSystemEventLoop;
use esp_idf_svc::hal::delay::FreeRtos;
use esp_idf_svc::hal::peripherals::Peripherals;
use esp_idf_svc::log::EspLogger;
use esp_idf_svc::nvs::EspDefaultNvsPartition;
use esp_idf_svc::sntp::{EspSntp, SyncStatus};
use hal::light::{Colour, IndicatorLight};

use board::Board;

const BOOTING: Colour = Colour::rgb(0, 0, 24);
const NETWORK_DOWN: Colour = Colour::rgb(24, 0, 24);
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
    let sysloop = EspSystemEventLoop::take()?;
    let nvs = EspDefaultNvsPartition::take()?;
    let mut board = Board::new(Peripherals::take()?)?;
    let _ = board.light.show(BOOTING);

    let mut wifi = match wifi::connect(board.modem, sysloop, nvs) {
        Ok(w) => w,
        Err(e) => {
            let _ = board.light.show(NETWORK_DOWN);
            return Err(e);
        }
    };
    let _sntp = sync_clock()?;
    let publisher = mqtt::MqttPublisher::connect(config::MONITOR_NAME)?;
    ota::mark_running_firmware_valid();

    let sensors = Sensors {
        co2: board.co2,
        air: board.air,
        barometer: board.barometer,
    };
    let mut monitor = Monitor::new(sensors, board.light, publisher);
    let boot = Instant::now();
    let mut last_wifi_check = 0;

    loop {
        let uptime_secs = boot.elapsed().as_secs();
        if uptime_secs - last_wifi_check >= SNAPSHOT_INTERVAL_SECS {
            last_wifi_check = uptime_secs;
            wifi::ensure_connected(&mut wifi);
        }
        monitor.tick(Moment {
            uptime_secs,
            unix_secs: unix_now(),
        });
        FreeRtos::delay_ms((TICK_SECS * 1000) as u32);
    }
}

/// Snapshots carry wall-clock timestamps, so wait for SNTP before the first.
fn sync_clock() -> Result<EspSntp<'static>> {
    let sntp = EspSntp::new_default()?;
    let start = Instant::now();
    while sntp.get_sync_status() != SyncStatus::Completed {
        if start.elapsed() > SNTP_TIMEOUT {
            log::warn!("SNTP not synced after {SNTP_TIMEOUT:?}; timestamps are wrong until it is");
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
