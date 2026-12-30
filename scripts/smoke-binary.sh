#!/usr/bin/env bash
# Run a built proc binary through a few real commands, on the OS and processor
# it was built for, so what a release ships is run before it goes out.
#
#   scripts/smoke-binary.sh target/x86_64-apple-darwin/release/proc
#
# It prints the version, lists processes and ports, and, outside Windows (whose
# shell PIDs are not Windows PIDs), starts a listener of its own on a port the
# system picks, finds it with `on` and stops it with `free`, which also checks
# that the port is free afterwards.
set -euo pipefail

bin=$1
"$bin" --version
"$bin" list --limit 3 >/dev/null
"$bin" ports >/dev/null

case "$(uname -s)" in
MINGW* | MSYS* | CYGWIN*)
    echo "ok: --version, list and ports"
    exit 0
    ;;
esac

log=$(mktemp)
python3 -u -m http.server 0 --bind 127.0.0.1 >"$log" 2>&1 &
server=$!
trap 'kill "$server" 2>/dev/null || true; rm -f "$log"' EXIT

port=
for _ in $(seq 1 100); do
    port=$(sed -n 's/.* port \([0-9][0-9]*\).*/\1/p' "$log" | head -1)
    [ -n "$port" ] && break
    sleep 0.1
done
if [ -z "$port" ]; then
    echo "::error::the test listener did not start: $(cat "$log")"
    exit 1
fi

"$bin" on ":$port"
"$bin" free ":$port" --yes
if "$bin" on ":$port" >/dev/null 2>&1; then
    echo "::error::port $port is still held after proc free"
    exit 1
fi
echo "ok: --version, list, ports, and on and free with a listener on :$port"
