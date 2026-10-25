trap 'exit 0' USR1

fake_wait() {
  while IFS= read -r unused; do
    :
  done
}

exec 9<&0
python3 "$(dirname "$0")/../../../server/tests/support/fake-agent-watchdog.py" "$$" "$PPID" "$log/watchdog-$$" <&9 &
watchdog=$!
exec 9<&-

while [ ! -f "$log/watchdog-$$" ]; do
  kill -0 "$watchdog" || exit 8
  sleep 0.01
done
rm "$log/watchdog-$$" || exit 8
