grace=$1
shift
(
    trap 'exit 0' TERM
    IFS= read -r _ <&3
    trap '' TERM HUP INT
    kill -TERM -"$$"
    sleep "$grace"
    kill -KILL -"$$"
) </dev/null >/dev/null 2>&1 &
exec 3<&-
exec "$@"
