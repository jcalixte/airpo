# Broker

Mosquitto for Airpo, deployed by Coolify from this folder (Docker Compose
build pack, base directory `/broker`). Coolify's Traefik terminates TLS on
`airpo-mqtt.apoena.dev:8883` and forwards plain MQTT to Mosquitto, which is
never published on the host. Topic contract and ACLs:
[ADR 0002](../docs/adr/0002-self-hosted-mqtt-json-snapshots.md), [`acl`](./acl).

## Accounts

Built from Coolify environment variables at every container start:

| Variable            | Account          | Can                                           |
|---------------------|------------------|-----------------------------------------------|
| `MQTT_OWNER_PASS`   | `owner`          | read `airpo/#`, send **Commands** (`just sub`) |
| `MQTT_BACKEND_PASS` | `backend`        | same as `owner` (future backend)              |
| `MQTT_HA_PASS`      | `homeassistant`  | read `airpo/#` and discovery                  |
| `MQTT_MONITORS`     | one per Monitor  | `salon:<password> chambre:<password>`; username = **Monitor name** |

Adding a **Monitor**: append `<name>:<password>` to `MQTT_MONITORS`, redeploy,
and put the same pair in `firmware/monitors/<name>.env`.

## One-time: the `mqtts` entrypoint on Coolify's proxy

Traefik entrypoints are static configuration, so they can't come from this
compose file. In Coolify → Servers → (server) → Proxy, add to the Traefik
service:

```yaml
ports:
  - '8883:8883'
command:
  - '--entrypoints.mqtts.address=:8883'
  # MQTT holds one TCP connection open for hours; Traefik v3 closes idle
  # connections after 60 s by default.
  - '--entrypoints.mqtts.transport.respondingTimeouts.readTimeout=0'
```

Then restart the proxy (every app on the server blips for a few seconds) and
open TCP 8883 in the host firewall if there is one.

## Check

```bash
openssl s_client -connect airpo-mqtt.apoena.dev:8883 -servername airpo-mqtt.apoena.dev </dev/null | head -5
just sub    # from the repo root, with .env filled from .env.example
```
