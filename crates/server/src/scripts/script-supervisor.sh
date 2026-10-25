trap ':' TERM
(
    trap 'exit 0' TERM
    IFS= read -r ownership
    trap '' TERM HUP INT
    kill -TERM -"$$"
    sleep "$2"
    kill -KILL -"$$"
) <&0 >/dev/null 2>&1 &
exec 0</dev/null
exec 2>&1
/bin/sh -c "$1"
