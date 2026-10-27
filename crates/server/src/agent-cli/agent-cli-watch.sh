IFS= read -r go || exit 1
trap ':' TERM
(
    trap '' TERM HUP INT
    IFS= read -r line
    [ "$line" = done ] && exit 0
    kill -TERM -"$$"
    sleep "$2"
    kill -KILL -"$$"
) <&0 >/dev/null 2>&1 &
exec 0</dev/null
/bin/sh -c "$1"
