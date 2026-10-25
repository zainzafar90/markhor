trap ':' TERM
(
    trap '' TERM HUP INT
    IFS= read -r ownership
    kill -TERM -"$$"
    sleep 3
    kill -KILL -"$$"
) <&0 >/dev/null 2>&1 &
exec 0</dev/null
exec 2>&1
/bin/sh -c "$1"
