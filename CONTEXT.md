# Airpo

A DIY indoor air-quality monitor built on an ESP32, an open, self-hosted alternative to commercial "10-in-1" monitors.

## Language

**Monitor**:
One physical Airpo device: an ESP32 plus its **Sensors**, placed in one spot.
_Avoid_: Station, device, node

**Sensor**:
A physical component that produces one or more **Measurements** (e.g. SCD41, SEN55, BMP280).
_Avoid_: Probe, module

**Measurement**:
A kind of quantity the **Monitor** tracks, such as CO₂, PM2.5 or the VOC **Index**.
_Avoid_: Metric, channel, value

**Reading**:
One timestamped value of one **Measurement**.
_Avoid_: Sample, data point

**Snapshot**:
All **Readings** of one **Monitor** taken at the same instant, with one timestamp and the **Status** at that instant.
_Avoid_: State, payload, frame, record

**Monitor name**:
The human-readable, unique identifier of a **Monitor**, chosen when it is set up (e.g. `salon`).
_Avoid_: Device ID, MAC, hostname

**Concentration**:
A **Measurement** with an absolute physical unit (ppm, µg/m³, °C, %RH, hPa).

**Index**:
A **Measurement** with no absolute unit, relative to the **Sensor**'s own learned baseline (the Sensirion VOC and NOx indices, 1–500).
_Avoid_: ppb, level

**Status**:
The overall air-quality verdict of a **Monitor** (good / moderate / poor), set by the worst of its CO₂, PM2.5, VOC **Index** and NOx **Index** at a given moment. Temperature, humidity, pressure, PM1, PM4 and PM10 never affect it.
_Avoid_: AQI, score, level

**Warm-up**:
The period after a **Monitor** starts during which a **Measurement** is not yet trustworthy and is left out of **Snapshots** (about 1 minute for PM, about 1 hour for the VOC and NOx **Indices**).
_Avoid_: Calibration, learning phase, boot

**Calibration**:
Correcting a **Sensor** against a known reference: the CO₂ baseline (automatic, or forced at 420 ppm in outdoor air) or the temperature offset.
_Avoid_: Warm-up, tuning

**Command**:
An instruction sent to one **Monitor** to change a setting (e.g. the temperature offset) or to trigger a **Calibration**.
_Avoid_: Order, request, config message

**Alert**:
An episode during which a **Monitor**'s **Status** stays poor for longer than a set duration, notified once when it starts and once when it ends.
_Avoid_: Notification, alarm, warning

## Relationships

- A **Monitor** has one or more **Sensors**
- A **Sensor** provides one or more **Measurements**; a **Measurement** comes from exactly one **Sensor** on a given **Monitor**
- A **Reading** belongs to exactly one **Measurement**
- Every **Measurement** is either a **Concentration** or an **Index**
- A **Monitor** has exactly one **Status** at a time, taken from its latest **Readings**
- A **Monitor** produces a stream of **Snapshots**; a **Snapshot** holds at most one **Reading** per **Measurement** of that **Monitor** (none for a **Measurement** still in **Warm-up**)
- A **Monitor** is identified by exactly one **Monitor name**
- An **Alert** belongs to exactly one **Monitor** and spans one or more consecutive poor **Statuses**
- A **Command** targets exactly one **Monitor**, addressed by its **Monitor name**

## Example dialogue

> **Dev:** "The VOC **Reading** says 250. Is that bad?"
> **Domain expert:** "VOC is an **Index**, not a **Concentration**: 100 is this **Monitor**'s normal and 250 means much worse than usual here. You can't compare it with another **Monitor**'s 250."

## Flagged ambiguities

- "Calibration" was used both for a **Sensor** settling after power-on and for correcting it against a reference. Resolved: the first is **Warm-up**, only the second is **Calibration**.
- "CO₂" can mean a true NDIR/photoacoustic **Concentration** or the "eCO₂" estimated from VOC by cheap sensors. Resolved: **CO₂** always means the true **Concentration** from the SCD41; eCO₂ is not used.
