#!/bin/sh
# Builds the password file from env at every start, so credentials live in
# Coolify's env settings and never in the repo or the image.
#   MQTT_OWNER_PASS    required, user `owner` (just sub, sending Commands)
#   MQTT_BACKEND_PASS  optional, user `backend`
#   MQTT_HA_PASS       optional, user `homeassistant`
#   MQTT_MONITORS      space-separated `<monitor name>:<password>` pairs; the
#                      MQTT username of a Monitor is its Monitor name (see acl)
set -eu

passwd=/mosquitto/run/passwd
mkdir -p /mosquitto/run
rm -f "$passwd"

add() {
    mosquitto_passwd -b "$passwd" "$1" "$2"
}

: "${MQTT_OWNER_PASS:?MQTT_OWNER_PASS must be set}"
mosquitto_passwd -c -b "$passwd" owner "$MQTT_OWNER_PASS"
if [ -n "${MQTT_BACKEND_PASS:-}" ]; then add backend "$MQTT_BACKEND_PASS"; fi
if [ -n "${MQTT_HA_PASS:-}" ]; then add homeassistant "$MQTT_HA_PASS"; fi

count=0
for entry in ${MQTT_MONITORS:-}; do
    name=${entry%%:*}
    pass=${entry#*:}
    case "$name" in
        owner|backend|homeassistant)
            echo "MQTT_MONITORS: '$name' is reserved" >&2
            exit 1
            ;;
    esac
    if [ -z "$name" ] || [ "$name" = "$entry" ] || [ -z "$pass" ]; then
        echo "MQTT_MONITORS: expected <monitor name>:<password>, got '$name:…'" >&2
        exit 1
    fi
    add "$name" "$pass"
    count=$((count + 1))
done
echo "airpo broker: $count Monitor account(s)"

chown -R mosquitto:mosquitto /mosquitto/run /mosquitto/data
chmod 0700 /mosquitto/run
chmod 0600 "$passwd"

exec mosquitto -c /mosquitto/config/mosquitto.conf
