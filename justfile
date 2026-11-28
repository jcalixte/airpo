# Host-side workspace (domain crate). Firmware recipes live in firmware/justfile
# as the `fw` module: `just fw::flash salon`.

mod fw 'firmware/justfile'

# Broker connection for `just sub`, from .env (gitignored).
set dotenv-load := true

# list recipes
default:
    @just --list --list-submodules

# run the host crates' tests
test:
    cargo test --workspace

# clippy over the host workspace
lint:
    cargo clippy --workspace --all-targets

# watch every Airpo topic on the broker (needs AIRPO_SUB_* in .env)
sub:
    mosquitto_sub -h "$AIRPO_SUB_HOST" -p 8883 --capath /etc/ssl/certs \
        -u "$AIRPO_SUB_USER" -P "$AIRPO_SUB_PASS" -t 'airpo/#' -v
