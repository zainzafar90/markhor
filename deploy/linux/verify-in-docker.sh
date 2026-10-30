#!/usr/bin/env bash
# Proves the Linux ARM64 build headless: tests, release build, serve, send,
# backup, restore and the bind guard, inside Docker. Run from the repo root.
set -euo pipefail

image="rust:1.99-bookworm"

docker run --rm --platform linux/arm64 \
  -v "$PWD":/src:ro \
  -v markhor-linux-target:/target \
  -v markhor-linux-cargo:/usr/local/cargo/registry \
  -w /src -e CARGO_TARGET_DIR=/target -e CARGO_BUILD_JOBS=4 \
  "$image" bash -euo pipefail -c '
    apt-get update -qq >/dev/null && apt-get install -y -qq python3 curl >/dev/null
    echo "== $(uname -srm), $(rustc --version)"

    cargo test --workspace --locked --no-fail-fast 2>&1 | grep -E "test result|FAILED" |
      awk "/FAILED/ {print} /test result/ {s+=\$4; f+=\$6} END {print \"tests passed\", s, \"failed\", f; exit f>0}"

    cargo build --release --locked -p markhor-server 2>&1 | tail -1
    markhor=/target/release/markhor
    data=$(mktemp -d)

    if "$markhor" serve --data-dir "$data" --harness fake --bind 0.0.0.0:7420 2>/dev/null; then
      echo "bind guard FAILED: public bind was allowed"; exit 1
    fi
    echo "bind guard refused 0.0.0.0"

    "$markhor" serve --data-dir "$data" --harness fake --bind 127.0.0.1:7420 >/tmp/serve.log 2>&1 &
    for _ in $(seq 1 50); do [ -f "$data/token" ] && break; sleep 0.2; done
    token=$(cat "$data/token")
    api() { curl -sf -H "Authorization: Bearer $token" -H "Content-Type: application/json" "$@"; }

    conv=$(python3 -c "import uuid,time; print(uuid.UUID(int=(int(time.time()*1000)<<80)|(7<<76)|(2<<62)|1))")
    cmd=$(python3 -c "import uuid,time; print(uuid.UUID(int=(int(time.time()*1000)<<80)|(7<<76)|(2<<62)|2))")
    api -X POST localhost:7420/v1/conversations -d "{\"conversation_id\":\"$conv\"}" >/dev/null
    env_id=$(api localhost:7420/v1/environment | python3 -c "import json,sys; print(json.load(sys.stdin)[\"environment_id\"])")
    api -X POST "localhost:7420/v1/conversations/$conv/commands" -d "{\"command_id\":\"$cmd\",\"kind\":\"queue_next\",\"text\":\"hello from linux\",\"settings\":{\"model\":null},\"expected_run_id\":null,\"expected_environment_id\":\"$env_id\"}" >/dev/null
    sleep 1
    api "localhost:7420/v1/conversations/$conv/blocks" | grep -q "Echo: hello from linux"
    echo "send and stream ok"

    "$markhor" backup --data-dir "$data" --to /tmp/backup.db
    if "$markhor" restore --data-dir "$data" --from /tmp/backup.db 2>/dev/null; then
      echo "restore FAILED: allowed while serving"; exit 1
    fi
    echo "restore refused while serving"

    kill %1; wait %1 || true
    "$markhor" restore --data-dir "$data" --from /tmp/backup.db
    "$markhor" pair --data-dir "$data" --host 127.0.0.1:7420 | sed -E "s/token=.*/token=<redacted>/"
    echo "== linux headless checks passed"
  '
