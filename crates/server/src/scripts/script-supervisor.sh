trap ':' TERM
exec 3<&0
(
    trap 'exit 0' TERM
    IFS= read -r ownership
    trap '' TERM HUP INT
    kill -TERM -"$$"
    sleep "$2"
    kill -KILL -"$$"
) <&3 3<&- >/dev/null 2>&1 &
exec 3<&- 0</dev/null
exec 2>&1
exec /bin/sh -c "$1"
