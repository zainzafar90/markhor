fake_wait() {
  while IFS= read -r unused; do
    :
  done
}

python3 "$(dirname "$0")/../../../server/tests/support/fake-agent-watchdog.py" "$$" "${MARKHOR_TEST_OWNER_PID:-$PPID}" "$log/watchdog-$$" </dev/null >/dev/null &
watchdog=$!

while [ ! -f "$log/watchdog-$$" ]; do
  kill -0 "$watchdog" || exit 8
  sleep 0.01
done
rm "$log/watchdog-$$" || exit 8
