# Self-hosted MQTT broker, one JSON message per Snapshot

Each **Monitor** publishes its **Snapshots** to a self-hosted Mosquitto broker on Coolify (MQTT over TLS on port 8883, one account and ACL per client) and knows nothing about who consumes them. It does not `POST` to a backend over HTTP. That way Home Assistant (through MQTT discovery), the future Gleam backend and any other tool can subscribe without firmware changes, and no third-party cloud ever sees the data. A **Snapshot** is a single JSON message on `airpo/<monitor name>/snapshot`, not one topic per **Measurement**. All **Readings** taken at one instant then share one timestamp and arrive together, so consumers have nothing to regroup.

## Considered options

- **HTTP `POST` to the backend**: one service fewer, but it couples the **Monitor** to one consumer and loses the free Home Assistant integration.
- **Managed cloud broker** (HiveMQ, EMQX): nothing to host, but a third party sees the data.
- **One topic per Measurement**: suits raw-value dashboards, but splits a **Snapshot** into about 11 messages.

## Consequences

- The broker is reachable from the internet, so TLS and per-client ACLs are mandatory: a **Monitor** may only write under `airpo/<its monitor name>/` and only read its own **Commands**. A **Monitor**'s MQTT username is its **Monitor name**, so one ACL pattern covers every **Monitor**.
- Coolify's Traefik terminates TLS on `:8883` (`mqtts` entrypoint, Let's Encrypt) and forwards plain MQTT to Mosquitto on the internal network.
- `airpo/<monitor name>/availability` is the MQTT Last Will (`online` / `offline`).
- **Commands** (including OTA) arrive on `airpo/<monitor name>/command/#`, writable only by the backend and the owner.
- While the internet is down, a **Monitor** can't publish; buffering is deferred.
