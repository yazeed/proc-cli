#!/usr/bin/env bash
# Run a built proc binary through a few real commands, on the OS and processor
# it was built for, so what a release ships is run before it goes out.
#
#   cargo build --release --target <target> --example listener
#   scripts/smoke-binary.sh target/<target>/release/proc target/<target>/release/examples/listener
#
# It prints the version and lists processes and ports, then starts the tests'
# own listener (examples/listener.rs: a free port, `PORT <n>` on stdout, gone
# after two minutes at most), finds it with `on` and stops it with `free`,
# which also checks that the port is free afterwards.
set -euo pipefail

bin=$1
listener=$2
"$bin" --version
"$bin" list --limit 3 >/dev/null
"$bin" ports >/dev/null

log=$(mktemp)
"$listener" >"$log" 2>&1 &
server=$!
trap 'kill "$server" 2>/dev/null || true; rm -f "$log"' EXIT

# the listener prints its port once it is bound; on a slow machine that can
# take a while, so wait up to 30 seconds, stopping as soon as it appears
port=
for _ in $(seq 1 300); do
    port=$(sed -n 's/^PORT \([0-9][0-9]*\).*/\1/p' "$log" | head -1)
    [ -n "$port" ] && break
    sleep 0.1
done
if [ -z "$port" ]; then
    echo "::error::the test listener printed no port: $(cat "$log")"
    exit 1
fi

"$bin" on ":$port"
"$bin" free ":$port" --yes
if "$bin" on ":$port" >/dev/null 2>&1; then
    echo "::error::port $port is still held after proc free"
    exit 1
fi
echo "ok: --version, list, ports, and on and free with a listener on :$port"
